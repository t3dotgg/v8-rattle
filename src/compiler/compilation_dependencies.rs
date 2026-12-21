// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compilation-dependencies.cc, src/compiler/compilation-dependencies.h

use std::ptr;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2, sort_with_comp_ptr_2};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, shl, shl_2, shl_4};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::flags::GCFlags;
use crate::src::base::hashing::{
    hash_combine, hash_combine_2, hash_combine_usize_2, hash_combine_with_2_args, hash_combine_with_3_args,
    hash_combine_with_4_args, hash_combine_with_arg, hash_value_usize,
};
use crate::src::base::hashmap::TemplateHashMapImplHandleValueEqual;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::logging::{check, check_3, check_eq, check_le, unreachable, v8_fatal};
use crate::src::common::globals::{ACQUIRE_LOAD, GarbageCollectionReason, TAGGED_SIZE_LOG2, WhereToStart};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ContextCellRef, ContextRef, HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NameRef,
    ObjectRef, ObjectRefHash, OddballType, OptionalJSObjectRef, OptionalMapRef, PropertyCellRef, RefSerializationKind,
    RefTraitsJSObject, ScopeInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle, trace_broker_missing_2};
use crate::src::copies::base::hashing::hash_combine_usize_i32;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_field_type;
use crate::src::copies::lib::ostream::{endl_plain, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::ContextCellState;
use crate::src::objects::dependent_code::{DependencyGroup, DependentCode};
use crate::src::objects::dictionary::{BaseNameDictionaryShape, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_accessor_pair, is_heap_number, is_js_object_heap_object};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{AccessorComponent, Object};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyCellType, PropertyConstness, PropertyKind, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::UnionContextCell;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy, ZoneObject};
use crate::src::zone::zone_containers::{ZoneUnorderedSet, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub zone: Ptr<Zone>,
    pub broker: Ptr<JSHeapBroker>,
    pub dependencies:
        ZoneUnorderedSet<Ptr<CompilationDependency>, CompilationDependencyHash, CompilationDependencyEqual>,
    pub commit_order: ZoneVector<Ptr<CompilationDependency>>,
}

impl CompilationDependencies {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.dependencies.destroy(); }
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
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().broker = broker;
        self.dependencies.construct(zone, 0);
        self.m().commit_order = ZoneVector::<Ptr<CompilationDependency>>::new(zone);
        broker.set_dependencies(self.p());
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

pub unsafe fn compilation_dependency_kind_to_string(kind: CompilationDependencyKind) -> Ptr<i8> {
    *COMPILATION_DEPENDENCY_KIND_TO_STRING_NAMES.p().cast::<Ptr<i8>>().offset(kind as isize)
}

pub static COMPILATION_DEPENDENCY_KIND_TO_STRING_NAMES: rt::Const<[Ptr<i8>; 21]> = rt::Const::new([
    Ptr::new(c"ConsistentJSFunctionViewDependency".as_ptr()),
    Ptr::new(c"ConstantInDictionaryPrototypeChainDependency".as_ptr()),
    Ptr::new(c"ElementsKindDependency".as_ptr()),
    Ptr::new(c"EmptyContextExtensionDependency".as_ptr()),
    Ptr::new(c"FieldConstnessDependency".as_ptr()),
    Ptr::new(c"FieldRepresentationDependency".as_ptr()),
    Ptr::new(c"FieldTypeDependency".as_ptr()),
    Ptr::new(c"GlobalPropertyDependency".as_ptr()),
    Ptr::new(c"InitialMapDependency".as_ptr()),
    Ptr::new(c"InitialMapInstanceSizePredictionDependency".as_ptr()),
    Ptr::new(c"NoSlackTrackingChangeDependency".as_ptr()),
    Ptr::new(c"OwnConstantDataPropertyDependency".as_ptr()),
    Ptr::new(c"OwnConstantDoublePropertyDependency".as_ptr()),
    Ptr::new(c"OwnConstantDictionaryPropertyDependency".as_ptr()),
    Ptr::new(c"OwnConstantElementDependency".as_ptr()),
    Ptr::new(c"ProtectorDependency".as_ptr()),
    Ptr::new(c"PrototypePropertyDependency".as_ptr()),
    Ptr::new(c"ContextCellDependency".as_ptr()),
    Ptr::new(c"StableMapDependency".as_ptr()),
    Ptr::new(c"TransitionDependency".as_ptr()),
    Ptr::new(c"ObjectSlotValueDependency".as_ptr()),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependency {
    pub vptr: Ptr<rt::Table>,
    pub kind: CompilationDependencyKind,
}

impl CompilationDependency {
    #[inline]
    pub unsafe fn new(kind: CompilationDependencyKind) -> Self {
        Self { vptr: Ptr::new(rt::table!(COMPILATION_DEPENDENCY_VTABLE)), kind }
    }

    #[inline(always)]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        ((*self.p().cast::<Ptr<CompilationDependencyVtable>>()).is_valid)(self.p().raw(), broker.raw())
    }

    /// Only these kinds have to change the heap before they can be installed.
    #[inline]
    pub unsafe fn needs_prepare_install(&self) -> bool {
        matches!(
            self.kind,
            CompilationDependencyKind::PrototypeProperty | CompilationDependencyKind::InitialMapInstanceSizePrediction
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_prepare_install(&self, broker: Ptr<JSHeapBroker>) {
        ((*self.p().cast::<Ptr<CompilationDependencyVtable>>()).prepare_install)(self.p().raw(), broker.raw())
    }

    #[inline]
    pub unsafe fn prepare_install(&self, broker: Ptr<JSHeapBroker>) { unreachable!() }

    #[inline(always)]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        ((*self.p().cast::<Ptr<CompilationDependencyVtable>>()).install)(self.p().raw(), broker.raw(), deps.raw())
    }

    #[inline]
    pub unsafe fn to_string(&self) -> Ptr<i8> { compilation_dependency_kind_to_string(self.kind) }

    #[inline(always)]
    pub unsafe fn hash(&self) -> usize { ((*self.p().cast::<Ptr<CompilationDependencyVtable>>()).hash)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        ((*self.p().cast::<Ptr<CompilationDependencyVtable>>()).equals)(self.p().raw(), that.raw())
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
        type_info: ptr::null(),
        slots: CompilationDependencyVtable {
            is_valid: |p0, p1| rt::pure_virtual(),
            prepare_install: |p0, p1| unsafe { (*p0).prepare_install(Ptr::new(p1)) },
            install: |p0, p1, p2| rt::pure_virtual(),
            hash: |p0| rt::pure_virtual(),
            equals: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::derives!(CompilationDependency as ZoneObject);

impl CompilationDependencyHash {
    pub unsafe fn call(&self, dep: Ptr<CompilationDependency>) -> usize {
        hash_combine_with_2_args(dep.kind, Ptr::to(&mut dep.hash()))
    }
}

impl CompilationDependencyEqual {
    pub unsafe fn call(&self, lhs: Ptr<CompilationDependency>, rhs: Ptr<CompilationDependency>) -> bool {
        lhs.kind == rhs.kind && lhs.equals(rhs)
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
        lhs: DirectHandle<UnionContextCell, Handle<UnionContextCell>>,
        rhs: Handle<UnionContextCell>,
    ) -> bool {
        hash1 == hash2 && lhs.is_identical_to(rhs)
    }
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.deps.construct_with_initial_capacity(
            8,
            HandleValueEqual { _empty: 0 },
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    #[inline]
    pub unsafe fn register(&self, object: Handle<UnionContextCell>, group: DependencyGroup) {
        // InstructionStream, which are per-local Isolate, cannot depend on objects
        // in the shared or RO heaps. Shared and RO heap dependencies are designed
        // to never invalidate assumptions. E.g., maps for shared structs do not
        // have transitions or change the shape of their fields. See
        // DependentCode::deoptimize_dependency_groups for corresponding DCHECK.
        if HeapLayout::in_writable_shared_space(object.deref_2().base)
            || HeapLayout::in_read_only_space(object.deref_2().base)
        {
            return;
        }
        self.deps
            .lookup_or_insert(object.p(), self.handle_value_hash(DirectHandle::from_handle(object)))
            .value
            .bitor_assign(group);
    }

    #[inline]
    pub unsafe fn install_all(&self, isolate: Ptr<Isolate>, code: Handle_2<Code>) {
        if V8_FLAGS.predictable.to_value() {
            self.install_all_predictable(isolate, code);
            return;
        }
        // With deduplication done we no longer rely on the object address for
        // hashing.
        let mut entry = self.deps.start();
        while !entry.is_null() {
            DependentCode::install_dependency(isolate, code, entry.key, entry.value);
            entry = self.deps.next(entry);
        }
        self.deps.invalidate();
    }

    #[inline]
    pub unsafe fn install_all_predictable(&self, isolate: Ptr<Isolate>, code: Handle_2<Code>) {
        check_3!(V8_FLAGS.predictable, c"v8_flags.predictable");
        // First, guarantee predictable iteration order.
        rt::scoped!(
            vector<Ptr<TemplateHashMapEntryMap>, allocator<Ptr<TemplateHashMapEntryMap>>>,
            entries = vector::<Ptr<TemplateHashMapEntryMap>, allocator<Ptr<TemplateHashMapEntryMap>>>::new()
        );
        entries.reserve(self.deps.occupancy() as usize);
        let mut entry = self.deps.start();
        while !entry.is_null() {
            entries.push_back_copy(entry);
            entry = self.deps.next(entry);
        }
        sort_with_comp_2::<
            _,
            Ptr<TemplateHashMapEntryMap>,
            Ptr<Ptr<TemplateHashMapEntryMap>>,
            __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<TemplateHashMapEntryMap>>>>,
        >(
            entries.begin_mut(),
            entries.end_mut(),
            |lhs: Ptr<TemplateHashMapEntryMap>, rhs: Ptr<TemplateHashMapEntryMap>| {
                lhs.key.arrow().base.ptr() < rhs.key.arrow().base.ptr()
            },
        );
        // With deduplication done we no longer rely on the object address for
        // hashing.
        for entry in rt::values(entries.begin_mut().__i, entries.end_mut().__i) {
            DependentCode::install_dependency(isolate, code, entry.key, entry.value);
        }
        self.deps.invalidate();
    }

    #[inline]
    pub unsafe fn handle_value_hash(&self, handle: DirectHandle<UnionContextCell, Handle<UnionContextCell>>) -> u32 {
        hash_value_usize(handle.arrow().arrow().base.ptr()) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub initial_map: MapRef,
}

rt::derives!(InitialMapDependency, base: CompilationDependency);

impl InitialMapDependency {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>, function: JSFunctionRef, initial_map: MapRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::InitialMap), function, initial_map };
        this.vptr = Ptr::new(rt::table!(INITIAL_MAP_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let function = <DirectHandle<JSFunction>>::from_handle(self.function.object());
        function.has_initial_map() && function.initial_map().base.base.eq(self.initial_map.object().deref().base.base)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.initial_map.object()), DependentCode::INITIAL_MAP_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_2(h.call(self.function.base.base.base.base), h.call(self.initial_map.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_initial_map();
        self.function.equals(zat.function.base.base.base.base) && self.initial_map.equals(zat.initial_map.base.base)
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
        type_info: ptr::null(),
        slots: InitialMapDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypePropertyDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub prototype: ObjectRef,
}

rt::derives!(PrototypePropertyDependency, base: CompilationDependency);

impl PrototypePropertyDependency {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>, function: JSFunctionRef, prototype: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::PrototypeProperty),
            function,
            prototype,
        };
        this.vptr = Ptr::new(rt::table!(PROTOTYPE_PROPERTY_DEPENDENCY_VTABLE));
        rt::dcheck!(this.function.has_instance_prototype(broker));
        rt::dcheck!(!this.function.prototype_requires_runtime_lookup(broker));
        rt::dcheck!(ObjectRef::equals(&this.function.instance_prototype(broker), this.prototype));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let function = <DirectHandle<JSFunction>>::from_handle(self.function.object());
        function.has_prototype_slot()
            && function.has_instance_prototype()
            && !function.prototype_requires_runtime_lookup()
            && function.instance_prototype().base.base.eq(self.prototype.object().deref_object().base)
    }

    #[inline]
    pub unsafe fn prepare_install(&self, broker: Ptr<JSHeapBroker>) {
        let function = <DirectHandle<JSFunction>>::from_handle(self.function.object());
        if !function.has_initial_map() {
            JSFunction::ensure_has_initial_map(broker.isolate(), function);
        }
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        let function = <DirectHandle<JSFunction>>::from_handle(self.function.object());
        check!(function.has_initial_map(), c"function->has_initial_map()");
        let initial_map = Handle_2::with_object(function.initial_map(), broker.isolate());
        deps.register(Handle::from_handle(initial_map), DependentCode::INITIAL_MAP_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_2(h.call(self.function.base.base.base.base), h.call(self.prototype))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_prototype_property();
        self.function.equals(zat.function.base.base.base.base) && self.prototype.equals(zat.prototype)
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
        type_info: ptr::null(),
        slots: PrototypePropertyDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe { (*p0).prepare_install(Ptr::new(p1)) },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableMapDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

rt::derives!(StableMapDependency, base: CompilationDependency);

impl StableMapDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::StableMap), map };
        this.vptr = Ptr::new(rt::table!(STABLE_MAP_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        // TODO(v8:11670): Consider turn this back into a CHECK inside the
        // constructor and depend_on_stable_map, if possible in light of concurrent
        // heap state modifications.
        !self.map.object().is_dictionary_map() && self.map.object().is_stable()
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.map.object()), DependentCode::PROTOTYPE_CHECK_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.map.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_stable_map();
        self.map.equals(zat.map.base.base)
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
        type_info: ptr::null(),
        slots: StableMapDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(ConstantInDictionaryPrototypeChainDependency, base: CompilationDependency);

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
        this.vptr = Ptr::new(rt::table!(CONSTANT_IN_DICTIONARY_PROTOTYPE_CHAIN_DEPENDENCY_VTABLE));
        rt::dcheck!(false);
        this
    }

    /// Checks that |constant| is still the value of accessing |property_name|
    /// starting at |receiver_map|.
    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool { !self.get_holder_if_valid(broker).is_null() }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        let isolate = broker.isolate();
        let holder = <DirectHandle<JSObject>>::from_handle(self.get_holder_if_valid(broker).to_handle_checked());
        let mut map = self.receiver_map.object();
        while map.prototype().base.base.ne(holder.deref().base.base) {
            map = handle::<_, Handle_2<Map>>(map.prototype().base.map(), isolate);
            // DCHECK(is_js_object_map(*map));  // Due to is_valid holding.
            deps.register(Handle::from_handle(map), DependentCode::PROTOTYPE_CHECK_GROUP);
        }
        // DCHECK(is_js_object_map(map->prototype()->map()));  // Due to is_valid holding.
        deps.register(
            Handle::from_handle(handle::<_, Handle_2<Map>>(map.prototype().base.map(), isolate)),
            DependentCode::PROTOTYPE_CHECK_GROUP,
        );
    }

    /// If the dependency is still valid, returns holder of the constant. Otherwise
    /// returns null.
    /// TODO(neis) Currently, invoking is_valid and then Install duplicates the call
    /// to get_holder_if_valid. Instead, consider letting is_valid change the state
    /// (and store the holder), or merge is_valid and Install.
    #[inline]
    pub unsafe fn get_holder_if_valid(&self, broker: Ptr<JSHeapBroker>) -> MaybeHandle<JSObject> {
        let mut isolate = broker.isolate();
        let mut prototype = self.receiver_map.object().prototype().base;
        let try_load = GetHolderIfValidClosure { this_: self.p(), isolate: isolate.p() };
        // TODO(jkummerow): Consider supporting Wasm structs in this loop (by
        // skipping over them) if that becomes a relevant use case.
        while is_js_object_heap_object(prototype) {
            // We only care about JSObjects because that's the only type of holder
            // (and types of prototypes on the chain to the holder) that
            // AccessInfoFactory::compute_property_access_info allows.
            let object = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(prototype);
            // We only support dictionary mode prototypes on the chain for this kind
            // of dependency.
            check!(!object.has_fast_properties(), c"!object->HasFastProperties()");
            let result = try_load.call(object.property_dictionary());
            if matches!(result, ValidationResult::FoundCorrect) {
                return MaybeHandle::from_handle(handle::<_, Handle_2<JSObject>>(object, isolate));
            } else if matches!(result, ValidationResult::FoundIncorrect) {
                return MaybeHandle::new();
            }
            // In case of kNotFound, continue walking up the chain.
            prototype = object.map().prototype().base;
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
    pub this_: Ptr<ConstantInDictionaryPrototypeChainDependency>,
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl GetHolderIfValidClosure {
    #[inline]
    pub unsafe fn call(&self, dictionary: Tagged<NameDictionary>) -> ValidationResult {
        let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(*self.isolate, <DirectHandle<Name>>::from_handle(self.this_.property_name.object()));
        if entry.is_not_found() {
            return ValidationResult::NotFound;
        }
        let details = dictionary.details_at_name_dictionary(entry);
        if !matches!(details.constness(), PropertyConstness::Const) {
            return ValidationResult::FoundIncorrect;
        }
        let dictionary_value = dictionary.value_at(entry);
        // We must be able to detect the case that the property |property_name|
        // of |holder| was originally a plain function |constant| (when creating
        // this dependency) and has since become an accessor whose getter is
        // |constant|. Therefore, we cannot just look at the property kind of
        // |details|, because that reflects the current situation, not the one
        // when creating this dependency.
        if details.kind() != self.this_.kind {
            return ValidationResult::FoundIncorrect;
        }
        let value: TaggedObject = if matches!(self.this_.kind, PropertyKind::Accessor) {
            if !is_accessor_pair(dictionary_value) {
                return ValidationResult::FoundIncorrect;
            }
            // Only supporting loading at the moment, so we only ever want the
            // getter.
            cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(dictionary_value)
                .get(AccessorComponent::ACCESSOR_GETTER)
        } else {
            dictionary_value
        };
        if value.eq(self.this_.constant.object().deref_object().base) {
            ValidationResult::FoundCorrect
        } else {
            ValidationResult::FoundIncorrect
        }
    }
}

impl ConstantInDictionaryPrototypeChainDependency {
    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_4_args::<_, _, _, _, Ptr<usize>, Ptr<usize>>(
            h.call(self.receiver_map.base.base),
            Ptr::to(&mut h.call(self.property_name.base.base)),
            Ptr::to(&mut h.call(self.constant)),
            Ptr::to(&mut (self.kind as i32)),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_constant_in_dictionary_prototype_chain();
        self.receiver_map.equals(zat.receiver_map.base.base)
            && self.property_name.equals(zat.property_name.base.base)
            && self.constant.equals(zat.constant)
            && self.kind == zat.kind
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
    type_info: ptr::null(),
    slots: ConstantInDictionaryPrototypeChainDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDataPropertyDependency {
    pub base: CompilationDependency,
    pub broker: Ptr<JSHeapBroker>,
    pub holder: JSObjectRef,
    pub map: MapRef,
    pub index: FieldIndex,
    pub value: ObjectRef,
}

rt::derives!(OwnConstantDataPropertyDependency, base: CompilationDependency);

impl OwnConstantDataPropertyDependency {
    #[inline]
    pub unsafe fn new(
        broker: Ptr<JSHeapBroker>,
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
        this.vptr = Ptr::new(rt::table!(OWN_CONSTANT_DATA_PROPERTY_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.holder.object().map().base.base.ne(self.map.object().deref().base.base) {
            trace_broker_missing_2!(self, self.broker, 477);
            return false;
        }
        let current_value = self.holder.object().raw_fast_property_at(self.index).base;
        let used_value = self.value.object().deref_object();
        if current_value.ne(used_value.base) {
            if self.broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 47>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 16>(
                                            shl_4(
                                                shl::<_, 36>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"Constant property value changed in \0")),
                                                ),
                                                self.holder.object(),
                                            ),
                                            Ptr::new(rt::literal(b" at FieldIndex \0")),
                                        ),
                                        self.index.property_index(),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        486,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_4_args::<_, _, _, _, Ptr<usize>, Ptr<usize>>(
            h.call(self.holder.base.base.base),
            Ptr::to(&mut h.call(self.map.base.base)),
            Ptr::to(&mut self.index.bit_field()),
            Ptr::to(&mut h.call(self.value)),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_own_constant_data_property();
        self.holder.equals(zat.holder.base.base.base)
            && self.map.equals(zat.map.base.base)
            && self.index.eq(zat.index)
            && self.value.equals(zat.value)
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
    type_info: ptr::null(),
    slots: OwnConstantDataPropertyDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDoublePropertyDependency {
    pub base: CompilationDependency,
    pub broker: Ptr<JSHeapBroker>,
    pub holder: JSObjectRef,
    pub map: MapRef,
    pub index: FieldIndex,
    pub value: Float64,
}

rt::derives!(OwnConstantDoublePropertyDependency, base: CompilationDependency);

impl OwnConstantDoublePropertyDependency {
    #[inline]
    pub unsafe fn new(
        broker: Ptr<JSHeapBroker>,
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
        this.vptr = Ptr::new(rt::table!(OWN_CONSTANT_DOUBLE_PROPERTY_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.holder.object().map().base.base.ne(self.map.object().deref().base.base) {
            trace_broker_missing_2!(self, self.broker, 531);
            return false;
        }
        let current_value = self.holder.object().raw_fast_property_at(self.index).base;
        let used_value = self.value;
        // Compare doubles by bit pattern.
        if !is_heap_number(current_value)
            || cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(current_value).value_as_bits() != used_value.get_bits()
        {
            if self.broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 47>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 16>(
                                            shl_4(
                                                shl::<_, 43>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(
                                                        b"Constant Double property value changed in \0",
                                                    )),
                                                ),
                                                self.holder.object(),
                                            ),
                                            Ptr::new(rt::literal(b" at FieldIndex \0")),
                                        ),
                                        self.index.property_index(),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        544,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_4_args::<_, _, _, _, Ptr<usize>, Ptr<usize>>(
            h.call(self.holder.base.base.base),
            Ptr::to(&mut h.call(self.map.base.base)),
            Ptr::to(&mut self.index.bit_field()),
            Ptr::to(&mut self.value.get_bits()),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_own_constant_double_property();
        self.holder.equals(zat.holder.base.base.base)
            && self.map.equals(zat.map.base.base)
            && self.index.eq(zat.index)
            && self.value.get_bits() == zat.value.get_bits()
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
    type_info: ptr::null(),
    slots: OwnConstantDoublePropertyDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(OwnConstantDictionaryPropertyDependency, base: CompilationDependency);

impl OwnConstantDictionaryPropertyDependency {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>, holder: JSObjectRef, index: InternalIndex, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantDictionaryProperty),
            holder,
            map: holder.map(broker),
            index,
            value,
        };
        this.vptr = Ptr::new(rt::table!(OWN_CONSTANT_DICTIONARY_PROPERTY_DEPENDENCY_VTABLE));
        // We depend on map() being cached.
        const { assert!(RefTraitsJSObject::REF_SERIALIZATION_KIND as i32 != RefSerializationKind::NeverSerialized as i32) };
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.holder.object().map().base.base.ne(self.map.object().deref().base.base) {
            trace_broker_missing_2!(self, broker, 594);
            return false;
        }
        let maybe_value = JSObject::dictionary_property_at_js_object(
            DirectHandle::from_handle(self.holder.object()),
            self.index,
            broker.isolate().heap_mut(),
        );
        if !maybe_value.to_bool() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 47>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 50>(
                                            shl_4(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                self.holder.object(),
                                            ),
                                            Ptr::new(rt::literal(
                                                b"has a value that might not safe to read at index \0",
                                            )),
                                        ),
                                        self.index.as_int(),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        605,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        let object = maybe_value.deref_mut_2().base.p();
        let a = self.value.object().deref_object().base;
        if (*object).ne(a) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 47>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 19>(
                                            shl_4(
                                                shl::<_, 36>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"Constant property value changed in \0")),
                                                ),
                                                self.holder.object(),
                                            ),
                                            Ptr::new(rt::literal(b" at InternalIndex \0")),
                                        ),
                                        self.index.as_int(),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        613,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_4_args::<_, _, _, _, Ptr<usize>, Ptr<usize>>(
            h.call(self.holder.base.base.base),
            Ptr::to(&mut h.call(self.map.base.base)),
            Ptr::to(&mut self.index.raw_value()),
            Ptr::to(&mut h.call(self.value)),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_own_constant_dictionary_property();
        self.holder.equals(zat.holder.base.base.base)
            && self.map.equals(zat.map.base.base)
            && self.index.eq(zat.index)
            && self.value.equals(zat.value)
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
    type_info: ptr::null(),
    slots: OwnConstantDictionaryPropertyDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsistentJSFunctionViewDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
}

rt::derives!(ConsistentJSFunctionViewDependency, base: CompilationDependency);

impl ConsistentJSFunctionViewDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::ConsistentJSFunctionView), function };
        this.vptr = Ptr::new(rt::table!(CONSISTENT_JS_FUNCTION_VIEW_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        self.function.is_consistent_with_heap_state(broker)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.function.base.base.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_consistent_js_function_view();
        self.function.equals(zat.function.base.base.base.base)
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
    type_info: ptr::null(),
    slots: ConsistentJSFunctionViewDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

rt::derives!(TransitionDependency, base: CompilationDependency);

impl TransitionDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::Transition), map };
        this.vptr = Ptr::new(rt::table!(TRANSITION_DEPENDENCY_VTABLE));
        rt::dcheck!(this.map.can_be_deprecated());
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool { !self.map.object().is_deprecated() }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.map.object()), DependentCode::TRANSITION_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.map.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_transition();
        self.map.equals(zat.map.base.base)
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
        type_info: ptr::null(),
        slots: TransitionDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(FieldRepresentationDependency, base: CompilationDependency);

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
        this.vptr = Ptr::new(rt::table!(FIELD_REPRESENTATION_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.map.object().is_deprecated() {
            return false;
        }
        self.representation
            .equals(self.map.object().instance_descriptors().get_details(self.descriptor).representation())
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        let owner = self.owner.object();
        check!(!owner.is_deprecated(), c"!owner->is_deprecated()");
        check!(
            self.representation.equals(owner.instance_descriptors().get_details(self.descriptor).representation()),
            c"representation_.Equals(owner->instance_descriptors() ->GetDetails(descriptor_) .representation())"
        );
        deps.register(Handle::from_handle(owner), DependentCode::FIELD_REPRESENTATION_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2(
            h.call(self.map.base.base),
            Ptr::to(&mut self.descriptor.as_int()),
            Ptr::to(&mut self.representation.kind()),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_field_representation();
        self.map.equals(zat.map.base.base)
            && self.descriptor.eq(zat.descriptor)
            && self.representation.equals(zat.representation)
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
        type_info: ptr::null(),
        slots: FieldRepresentationDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(FieldTypeDependency, base: CompilationDependency);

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
        this.vptr = Ptr::new(rt::table!(FIELD_TYPE_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.map.object().is_deprecated() {
            return false;
        }
        self.type_.object().deref_object().eq(self
            .map
            .object()
            .instance_descriptors()
            .get_field_type(self.descriptor)
            .base
            .base)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        let owner = self.owner.object();
        check!(!owner.is_deprecated(), c"!owner->is_deprecated()");
        let _cmp = cmp_eq_impl_lhs_field_type(
            self.type_.object().deref_object(),
            owner.instance_descriptors().get_field_type(self.descriptor),
        );
        rt::check!(_cmp, v8_fatal, c"*type_.object() == owner->instance_descriptors()->GetFieldType(descriptor_)");
        deps.register(Handle::from_handle(owner), DependentCode::FIELD_TYPE_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2(
            h.call(self.map.base.base),
            Ptr::to(&mut self.descriptor.as_int()),
            Ptr::to(&mut h.call(self.type_)),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_field_type();
        self.map.equals(zat.map.base.base) && self.descriptor.eq(zat.descriptor) && self.type_.equals(zat.type_)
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
        type_info: ptr::null(),
        slots: FieldTypeDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(FieldConstnessDependency, base: CompilationDependency);

impl FieldConstnessDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::FieldConstness),
            map,
            owner,
            descriptor,
        };
        this.vptr = Ptr::new(rt::table!(FIELD_CONSTNESS_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.map.object().is_deprecated() {
            return false;
        }
        matches!(
            self.map.object().instance_descriptors().get_details(self.descriptor).constness(),
            PropertyConstness::Const
        )
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        let owner = self.owner.object();
        check!(!owner.is_deprecated(), c"!owner->is_deprecated()");
        let _cmp =
            matches!(owner.instance_descriptors().get_details(self.descriptor).constness(), PropertyConstness::Const);
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == owner->instance_descriptors()->GetDetails(descriptor_).constness()"
        );
        deps.register(Handle::from_handle(owner), DependentCode::FIELD_CONST_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine(h.call(self.map.base.base), Ptr::to(&mut self.descriptor.as_int()))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_field_constness();
        self.map.equals(zat.map.base.base) && self.descriptor.eq(zat.descriptor)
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
        type_info: ptr::null(),
        slots: FieldConstnessDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(GlobalPropertyDependency, base: CompilationDependency);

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
        this.vptr = Ptr::new(rt::table!(GLOBAL_PROPERTY_DEPENDENCY_VTABLE));
        rt::dcheck!(this.type_ == this.cell.property_details().cell_type());
        rt::dcheck!(this.read_only == this.cell.property_details().is_read_only());
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let cell = <DirectHandle<PropertyCell>>::from_handle(self.cell.object());
        // The dependency is never valid if the cell is 'invalidated'. This is
        // marked by setting the value to the hole.
        if cell.value().eq(broker.isolate().factory().property_cell_hole_value().deref().base.base) {
            return false;
        }
        if self.type_ != cell.property_details().cell_type() || self.read_only != cell.property_details().is_read_only()
        {
            return false;
        }
        // A same-map store can replace the value between the broker's read of the
        // value and its read of the value's map. The replaced object can then
        // transition without changing the cell details, and the recorded map stays
        // stable, so neither existing check catches it.
        if self.value_map.has_value() {
            let value = cell.value();
            if !is_heap_object(value)
                || cast::<HeapObject, Object, _, TaggedHeapObject>(value).map().base.base.ne(Ptr::to(
                    &mut self.value_map.arrow(),
                )
                .arrow()
                .object()
                .deref()
                .base
                .base)
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 47>(
                                    shl::<_, 3>(
                                        shl_4::<_, _, PropertyCell>(
                                            shl::<_, 30>(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                Ptr::new(rt::literal(b"Value map change detected in \0")),
                                            ),
                                            cell,
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            874,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.cell.object()), DependentCode::PROPERTY_CELL_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_i32(
            h.call(self.cell.base.base),
            Ptr::to(&mut (self.type_ as i32)),
            self.read_only.p(),
            Ptr::to(&mut if self.value_map.has_value() { h.call(self.value_map.deref().base.base) } else { 0 }),
        )
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_global_property();
        if self.value_map.has_value() != zat.value_map.has_value() {
            return false;
        }
        if self.value_map.has_value()
            && !Ptr::to(&mut self.value_map.arrow()).arrow().equals(zat.value_map.deref().base.base)
        {
            return false;
        }
        self.cell.equals(zat.cell.base.base) && self.type_ == zat.type_ && self.read_only == zat.read_only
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
        type_info: ptr::null(),
        slots: GlobalPropertyDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellDependency {
    pub base: CompilationDependency,
    pub slot: ContextCellRef,
    pub state: ContextCellState,
}

rt::derives!(ContextCellDependency, base: CompilationDependency);

impl ContextCellDependency {
    #[inline]
    pub unsafe fn new(slot: ContextCellRef, state: ContextCellState) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::ContextCell), slot, state };
        this.vptr = Ptr::new(rt::table!(CONTEXT_CELL_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool { self.slot.state() == self.state }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.slot.object()), DependentCode::CONTEXT_CELL_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_2_args(h.call(self.slot.base.base), self.state.p())
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_context_cell();
        self.slot.equals(zat.slot.base.base) && self.state == zat.state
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
        type_info: ptr::null(),
        slots: ContextCellDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyContextExtensionDependency {
    pub base: CompilationDependency,
    pub scope_info: ScopeInfoRef,
}

rt::derives!(EmptyContextExtensionDependency, base: CompilationDependency);

impl EmptyContextExtensionDependency {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::EmptyContextExtension), scope_info };
        this.vptr = Ptr::new(rt::table!(EMPTY_CONTEXT_EXTENSION_DEPENDENCY_VTABLE));
        // DCHECK(v8_flags.empty_context_extension_dep);
        rt::dcheck!(scope_info.sloppy_eval_can_extend_vars());
        // DCHECK(!HeapLayout::in_read_only_space(*scope_info.object()));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool { !self.scope_info.some_context_has_extension() }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.scope_info.object()), DependentCode::EMPTY_CONTEXT_EXTENSION_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.scope_info.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_empty_context_extension();
        self.scope_info.equals(zat.scope_info.base.base)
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
        type_info: ptr::null(),
        slots: EmptyContextExtensionDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectorDependency {
    pub base: CompilationDependency,
    pub cell: PropertyCellRef,
}

rt::derives!(ProtectorDependency, base: CompilationDependency);

impl ProtectorDependency {
    #[inline]
    pub unsafe fn new(cell: PropertyCellRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::Protector), cell };
        this.vptr = Ptr::new(rt::table!(PROTECTOR_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let cell = <DirectHandle<PropertyCell>>::from_handle(self.cell.object());
        cell.value().eq(Smi::from_int(Protectors::PROTECTOR_VALID).base)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.cell.object()), DependentCode::PROPERTY_CELL_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.cell.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_protector();
        self.cell.equals(zat.cell.base.base)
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
        type_info: ptr::null(),
        slots: ProtectorDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

/// Check that an object slot will not change during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSlotValueDependency {
    pub base: CompilationDependency,
    pub object: Handle_2<HeapObject>,
    pub offset: i32,
    pub value: Handle<Object>,
}

rt::derives!(ObjectSlotValueDependency, base: CompilationDependency);

impl ObjectSlotValueDependency {
    #[inline]
    pub unsafe fn new(object: HeapObjectRef, offset: i32, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::ObjectSlotValue),
            object: object.object(),
            offset,
            value: value.object(),
        };
        this.vptr = Ptr::new(rt::table!(OBJECT_SLOT_VALUE_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let current_value: TaggedObject = if self.offset as usize == offset_of!(HeapObject, map) {
            TaggedObject::from_tagged_impl(self.object.map().base.base)
        } else {
            <TaggedField<Object>>::relaxed_load::<TaggedObject>(self.object.deref_heap_object(), self.offset)
        };
        self.value.deref_object().eq(current_value.base)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        hash_combine_2(self.object.base.address(), self.offset.p(), Ptr::to(&mut self.value.address()))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_object_slot_value();
        self.object.address() == zat.object.address()
            && self.offset == zat.offset
            && self.value.address() == zat.value.address()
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
        type_info: ptr::null(),
        slots: ObjectSlotValueDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindDependency {
    pub base: CompilationDependency,
    pub site: AllocationSiteRef,
    pub kind: ElementsKind,
}

rt::derives!(ElementsKindDependency, base: CompilationDependency);

impl ElementsKindDependency {
    #[inline]
    pub unsafe fn new(site: AllocationSiteRef, kind: ElementsKind) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::ElementsKind), site, kind };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_KIND_DEPENDENCY_VTABLE));
        rt::dcheck!(AllocationSite::should_track(this.kind));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let site = <DirectHandle<AllocationSite>>::from_handle(self.site.object());
        let kind: ElementsKind = if site.points_to_literal() {
            site.boilerplate_with_tag(ACQUIRE_LOAD).map().elements_kind()
        } else {
            site.get_elements_kind()
        };
        self.kind == kind
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {
        deps.register(Handle::from_handle(self.site.object()), DependentCode::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP);
    }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine(h.call(self.site.base.base), Ptr::to(&mut (self.kind as i32)))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_elements_kind();
        self.site.equals(zat.site.base.base) && self.kind == zat.kind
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
        type_info: ptr::null(),
        slots: ElementsKindDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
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

rt::derives!(OwnConstantElementDependency, base: CompilationDependency);

impl OwnConstantElementDependency {
    #[inline]
    pub unsafe fn new(holder: JSObjectRef, index: u32, element: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantElement),
            holder,
            index,
            element,
        };
        this.vptr = Ptr::new(rt::table!(OWN_CONSTANT_ELEMENT_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let holder = self.holder.object().deref();
        let maybe_element = self.holder.get_own_constant_element_from_heap(
            broker,
            holder.elements(),
            holder.get_elements_kind(),
            self.index,
        );
        if !maybe_element.base.has_value() {
            return false;
        }
        let object = maybe_element.value_mut().base.p();
        let a = self.element.object().deref_object().base;
        (*object).eq(a)
    }

    #[inline]
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_3_args(h.call(self.holder.base.base.base), self.index.p(), Ptr::to(&mut h.call(self.element)))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_own_constant_element();
        self.holder.equals(zat.holder.base.base.base) && self.index == zat.index && self.element.equals(zat.element)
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
        type_info: ptr::null(),
        slots: OwnConstantElementDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSlackTrackingChangeDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

rt::derives!(NoSlackTrackingChangeDependency, base: CompilationDependency);

impl NoSlackTrackingChangeDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::NoSlackTrackingChange), map };
        this.vptr = Ptr::new(rt::table!(NO_SLACK_TRACKING_CHANGE_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.map.construction_counter() != 0 && self.map.object().construction_counter() == 0 {
            // Slack tracking finished during compilation.
            return false;
        }
        self.map.unused_property_fields() == self.map.object().unused_property_fields()
            && self.map.get_in_object_properties() == self.map.object().get_in_object_properties()
    }

    #[inline]
    pub unsafe fn install(&self, p1: Ptr<JSHeapBroker>, p2: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_with_arg(h.call(self.map.base.base))
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_no_slack_tracking_change();
        self.map.equals(zat.map.base.base)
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
        type_info: ptr::null(),
        slots: NoSlackTrackingChangeDependencyVtable {
            is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
            prepare_install: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CompilationDependency).prepare_install(Ptr::new(p1))
            },
            install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
            hash: |p0| unsafe { (*p0).hash() },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapInstanceSizePredictionDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub instance_size: i32,
}

rt::derives!(InitialMapInstanceSizePredictionDependency, base: CompilationDependency);

impl InitialMapInstanceSizePredictionDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef, instance_size: i32) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::InitialMapInstanceSizePrediction),
            function,
            instance_size,
        };
        this.vptr = Ptr::new(rt::table!(INITIAL_MAP_INSTANCE_SIZE_PREDICTION_DEPENDENCY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_valid(&self, broker: Ptr<JSHeapBroker>) -> bool {
        // The dependency is valid if the prediction is the same as the current
        // slack tracking result.
        if !self.function.object().has_initial_map() {
            return false;
        }
        let instance_size = self.function.object().compute_instance_size_with_min_slack(broker.isolate());
        instance_size == self.instance_size
    }

    #[inline]
    pub unsafe fn prepare_install(&self, broker: Ptr<JSHeapBroker>) {
        self.function.object().complete_inobject_slack_tracking_if_active(broker.isolate());
    }

    #[inline]
    // DCHECK(!function.object() ->initial_map() ->is_inobject_slack_tracking_in_progress());
    pub unsafe fn install(&self, broker: Ptr<JSHeapBroker>, deps: Ptr<PendingDependencies>) {}

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine(h.call(self.function.base.base.base.base), self.instance_size.p())
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<CompilationDependency>) -> bool {
        let zat = that.as_initial_map_instance_size_prediction();
        self.function.equals(zat.function.base.base.base.base) && self.instance_size == zat.instance_size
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
    type_info: ptr::null(),
    slots: InitialMapInstanceSizePredictionDependencyVtable {
        is_valid: |p0, p1| unsafe { (*p0).is_valid(Ptr::new(p1)) },
        prepare_install: |p0, p1| unsafe { (*p0).prepare_install(Ptr::new(p1)) },
        install: |p0, p1, p2| unsafe { (*p0).install(Ptr::new(p1), Ptr::new(p2)) },
        hash: |p0| unsafe { (*p0).hash() },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

impl CompilationDependencies {
    /// Records {dependency} if not null.
    pub unsafe fn record_dependency(&self, dependency: Ptr<CompilationDependency>) {
        if !dependency.is_null() {
            self.dependencies.insert_copy(dependency.p());
        }
    }

    /// Return the initial map of {function} and record the assumption that it
    /// stays the initial map.
    pub unsafe fn depend_on_initial_map(&self, function: JSFunctionRef) -> MapRef {
        let map = function.initial_map(self.broker);
        self.record_dependency(self.zone.make(InitialMapDependency::new(self.broker, function, map)).cast());
        map
    }

    /// Return the "prototype" property of the given function and record the
    /// assumption that it doesn't change.
    pub unsafe fn depend_on_prototype_property(&self, function: JSFunctionRef) -> HeapObjectRef {
        let prototype = function.instance_prototype(self.broker);
        self.record_dependency(
            self.zone.make(PrototypePropertyDependency::new(self.broker, function, prototype.base)).cast(),
        );
        prototype
    }

    /// Record the assumption that {map} stays stable.
    pub unsafe fn depend_on_stable_map(&self, map: MapRef) {
        if map.can_transition() {
            self.record_dependency(self.zone.make(StableMapDependency::new(map)).cast());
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
        &self,
        receiver_map: MapRef,
        property_name: NameRef,
        constant: ObjectRef,
        kind: PropertyKind,
    ) {
        self.record_dependency(
            self.zone
                .make(ConstantInDictionaryPrototypeChainDependency::new(receiver_map, property_name, constant, kind))
                .cast(),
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
        &self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> PropertyConstness {
        let constness = map.get_property_details(self.broker, descriptor).constness();
        if matches!(constness, PropertyConstness::Mutable) {
            return constness;
        }
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::can_have_fast_transitionable_elements_kind_with_instance_type(map.instance_type()) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !map.is_stable() {
                return PropertyConstness::Mutable;
            }
            self.depend_on_stable_map(map);
        }
        rt::dcheck!(matches!(constness, PropertyConstness::Const));
        self.record_dependency(self.zone.make(FieldConstnessDependency::new(map, owner, descriptor)).cast());
        PropertyConstness::Const
    }

    pub unsafe fn field_constness_dependency_off_the_record(
        &self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> optional_2<Ptr<CompilationDependency>> {
        rt::dcheck!(matches!(map.get_property_details(self.broker, descriptor).constness(), PropertyConstness::Const));
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::can_have_fast_transitionable_elements_kind_with_instance_type(map.instance_type()) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !map.is_stable() {
                return optional_2::new();
            }
            self.depend_on_stable_map(map);
        }
        optional_2::from_value_ptr(self.zone.make(FieldConstnessDependency::new(map, owner, descriptor)))
    }

    /// Record the assumption that neither {cell}'s {CellType} changes, nor the
    /// {is_read_only()} flag of {cell}'s {PropertyDetails}.
    pub unsafe fn depend_on_global_property(&self, cell: PropertyCellRef) {
        let type_ = cell.property_details().cell_type();
        let read_only = cell.property_details().is_read_only();
        // Read the map through the broker so validation checks the same map the
        // compiler used.
        let mut value_map = OptionalMapRef::new();
        if matches!(type_, PropertyCellType::ConstantType) {
            let value = cell.value(self.broker);
            if value.is_heap_object() {
                value_map = OptionalMapRef::from_ref_map_ref(value.as_heap_object().map(self.broker));
            }
        }
        self.record_dependency(self.zone.make(GlobalPropertyDependency::new(cell, type_, read_only, value_map)).cast());
    }

    /// Record a property assumption in the script context slot.
    pub unsafe fn depend_on_context_cell_context_ref(
        &self,
        script_context: ContextRef,
        index: usize,
        state: ContextCellState,
        broker: Ptr<JSHeapBroker>,
    ) -> bool {
        if !script_context.object().has_context_cells() {
            return false;
        }
        let value = script_context.get(broker, index as i32);
        if !value.to_bool() || !Ptr::to(&mut value.arrow_object_ref()).arrow().is_context_cell() {
            return false;
        }
        let slot = Ptr::to(&mut value.arrow_object_ref()).arrow().as_context_cell();
        self.record_dependency(self.zone.make(ContextCellDependency::new(slot, state)).cast());
        true
    }

    pub unsafe fn depend_on_context_cell(&self, slot: ContextCellRef, state: ContextCellState) -> bool {
        self.record_dependency(self.zone.make(ContextCellDependency::new(slot, state)).cast());
        true
    }

    /// Record the assumption that respective contexts do not have context
    /// extension, if true.
    pub unsafe fn depend_on_empty_context_extension(&self, scope_info: ScopeInfoRef) -> bool {
        if !V8_FLAGS.empty_context_extension_dep.to_value() {
            return false;
        }
        rt::dcheck!(scope_info.sloppy_eval_can_extend_vars());
        if HeapLayout::in_read_only_space(scope_info.object().deref().base)
            || scope_info.object().some_context_has_extension()
        {
            // There are respective contexts with non-empty context extension, so
            // dynamic checks are required.
            return false;
        }
        self.record_dependency(self.zone.make(EmptyContextExtensionDependency::new(scope_info)).cast());
        true
    }

    /// Return the validity of the given protector and, if true, record the
    /// assumption that the protector remains valid.
    pub unsafe fn depend_on_protector(&self, cell: PropertyCellRef) -> bool {
        cell.cache_as_protector(self.broker);
        if cell.value(self.broker).as_smi() != Protectors::PROTECTOR_VALID {
            return false;
        }
        self.record_dependency(self.zone.make(ProtectorDependency::new(cell)).cast());
        true
    }

    pub unsafe fn depend_on_mega_dom_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(self.broker, self.broker.isolate().factory().mega_dom_protector()))
    }

    pub unsafe fn depend_on_no_profiling_protector(&self) -> bool {
        if self.broker.isolate().is_profiling() {
            return false;
        }
        self.depend_on_protector(make_ref_handle(self.broker, self.broker.isolate().factory().no_profiling_protector()))
    }

    pub unsafe fn depend_on_no_undetectable_objects_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().no_undetectable_objects_protector(),
        ))
    }

    /// Convenience wrappers around {depend_on_protector}.
    pub unsafe fn depend_on_array_buffer_detaching_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().array_buffer_detaching_protector(),
        ))
    }

    pub unsafe fn depend_on_array_buffer_mutable_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().array_buffer_mutable_protector(),
        ))
    }

    pub unsafe fn depend_on_array_iterator_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().array_iterator_protector(),
        ))
    }

    pub unsafe fn depend_on_array_species_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().array_species_protector(),
        ))
    }

    pub unsafe fn depend_on_no_elements_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(self.broker, self.broker.isolate().factory().no_elements_protector()))
    }

    pub unsafe fn depend_on_no_date_time_configuration_change_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().no_date_time_configuration_change_protector(),
        ))
    }

    pub unsafe fn depend_on_promise_hook_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(self.broker, self.broker.isolate().factory().promise_hook_protector()))
    }

    pub unsafe fn depend_on_promise_species_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().promise_species_protector(),
        ))
    }

    pub unsafe fn depend_on_promise_then_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(self.broker, self.broker.isolate().factory().promise_then_protector()))
    }

    pub unsafe fn depend_on_string_wrapper_to_primitive_protector(&self) -> bool {
        self.depend_on_protector(make_ref_handle(
            self.broker,
            self.broker.isolate().factory().string_wrapper_to_primitive_protector(),
        ))
    }

    /// Record the assumption that {site}'s {ElementsKind} doesn't change.
    pub unsafe fn depend_on_elements_kind(&self, site: AllocationSiteRef) {
        let kind: ElementsKind = if site.points_to_literal() {
            Ptr::to(&mut site.boilerplate(self.broker).value()).map(self.broker).elements_kind()
        } else {
            site.get_elements_kind()
        };
        if AllocationSite::should_track(kind) {
            self.record_dependency(self.zone.make(ElementsKindDependency::new(site, kind)).cast());
        }
    }

    /// Check that an object slot will not change during compilation.
    pub unsafe fn depend_on_object_slot_value(&self, object: HeapObjectRef, offset: i32, value: ObjectRef) {
        self.record_dependency(self.zone.make(ObjectSlotValueDependency::new(object, offset, value)).cast());
    }

    pub unsafe fn depend_on_own_constant_element(&self, holder: JSObjectRef, index: u32, element: ObjectRef) {
        self.record_dependency(self.zone.make(OwnConstantElementDependency::new(holder, index, element)).cast());
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given property.
    pub unsafe fn depend_on_own_constant_data_property(
        &self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: ObjectRef,
    ) {
        self.record_dependency(
            self.zone.make(OwnConstantDataPropertyDependency::new(self.broker, holder, map, index, value)).cast(),
        );
    }

    pub unsafe fn depend_on_own_constant_double_property(
        &self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: Float64,
    ) {
        self.record_dependency(
            self.zone.make(OwnConstantDoublePropertyDependency::new(self.broker, holder, map, index, value)).cast(),
        );
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given dictionary property.
    pub unsafe fn depend_on_own_constant_dictionary_property(
        &self,
        holder: JSObjectRef,
        index: InternalIndex,
        value: ObjectRef,
    ) {
        self.record_dependency(
            self.zone.make(OwnConstantDictionaryPropertyDependency::new(self.broker, holder, index, value)).cast(),
        );
    }
}

#[inline(always)]
pub unsafe fn trace_invalid_compilation_dependency(broker: Ptr<JSHeapBroker>, d: Ptr<CompilationDependency>) {
    // DCHECK(v8_flags.trace_compilation_dependencies);
    rt::dcheck!(!d.is_valid(broker));
    printf(c"Compilation aborted due to invalid dependency: %s\n".p(), rt::va!(d.to_string()));
}

impl CompilationDependencies {
    /// Puts the dependencies into the order in which Commit goes through them. To
    /// be called on the background thread when all of them are recorded.
    pub unsafe fn prepare_for_commit(&self) {
        // The main thread has none of this in its caches: the nodes of the hash set,
        // the dependencies, and the refs and handles that they lead to were all
        // written by the background thread. The nodes form a list, where each one has
        // to arrive before the next can be loaded. With an array the processor works
        // on several dependencies at the same time. Runs of the same kind let it
        // predict where their virtual calls go.
        self.commit_order.clear();
        self.commit_order.reserve(self.dependencies.size());
        let begin = self.dependencies.begin_mut();
        let end = self.dependencies.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let dep = *begin.deref();
            self.commit_order.push_back_copy(dep.p());
            begin.inc();
        }
        sort_with_comp_ptr_2(
            self.commit_order.begin_mut(),
            self.commit_order.end_mut(),
            |lhs: Ptr<CompilationDependency>, rhs: Ptr<CompilationDependency>| -> bool {
                if lhs.kind != rhs.kind {
                    return (lhs.kind as i32) < rhs.kind as i32;
                }
                // The order in the zone, which --predictable relies on.
                lhs < rhs
            },
        );
    }

    pub unsafe fn is_still_valid(&self, dependency: Ptr<CompilationDependency>) -> bool {
        if dependency.is_valid(self.broker) {
            return true;
        }
        if V8_FLAGS.trace_compilation_dependencies.to_value() {
            trace_invalid_compilation_dependency(self.broker, dependency);
        }
        false
    }

    pub unsafe fn commit(&self, code: Handle_2<Code>) -> bool {
        if self.commit_order.size() != self.dependencies.size() {
            self.prepare_for_commit();
        }
        // prepare_install might allocate, and it might invalidate other dependencies.
        // For example, PrototypePropertyDependency::prepare_install can call
        // ensure_has_initial_map, which can invalidate a StableMapDependency on the
        // prototype object's map. So this has to be done before all else.
        for dep in rt::values(self.commit_order.begin_mut(), self.commit_order.end_mut()) {
            if !dep.needs_prepare_install() {
                continue;
            }
            if !self.is_still_valid(dep) {
                return false;
            }
            dep.dyn_prepare_install(self.broker);
        }
        {
            rt::local!(pending_deps = PendingDependencies::construct(self.zone));
            for dep in rt::values(self.commit_order.begin_mut(), self.commit_order.end_mut()) {
                if !self.is_still_valid(dep) {
                    return false;
                }
                dep.install(self.broker, pending_deps);
            }
            pending_deps.install_all(self.broker.isolate(), code);
        }
        // It is even possible that a GC during the above installations invalidated
        // one of the dependencies. However, this should only affect function
        // consistency dependencies, which we assert below. It is safe to return
        // successfully in this case, because since the function state was deemed
        // consistent above, that means the compilation saw a self-consistent state
        // of the jsfunction.
        if V8_FLAGS.stress_gc_during_compilation.to_value() {
            self.broker.isolate().heap_mut().precise_collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
        }
        true
    }
}

impl CompilationDependency {
    // DCHECK(Is##Name());
    pub unsafe fn as_consistent_js_function_view(&self) -> Ptr<ConsistentJSFunctionViewDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_constant_in_dictionary_prototype_chain(
        &self,
    ) -> Ptr<ConstantInDictionaryPrototypeChainDependency> {
        self.p().cast()
    }

    // DCHECK(Is##Name());
    pub unsafe fn as_context_cell(&self) -> Ptr<ContextCellDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_elements_kind(&self) -> Ptr<ElementsKindDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_empty_context_extension(&self) -> Ptr<EmptyContextExtensionDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_field_constness(&self) -> Ptr<FieldConstnessDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_field_representation(&self) -> Ptr<FieldRepresentationDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_field_type(&self) -> Ptr<FieldTypeDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_global_property(&self) -> Ptr<GlobalPropertyDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_initial_map(&self) -> Ptr<InitialMapDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_initial_map_instance_size_prediction(&self) -> Ptr<InitialMapInstanceSizePredictionDependency> {
        self.p().cast()
    }

    // DCHECK(Is##Name());
    pub unsafe fn as_no_slack_tracking_change(&self) -> Ptr<NoSlackTrackingChangeDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_object_slot_value(&self) -> Ptr<ObjectSlotValueDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_own_constant_data_property(&self) -> Ptr<OwnConstantDataPropertyDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_own_constant_dictionary_property(&self) -> Ptr<OwnConstantDictionaryPropertyDependency> {
        self.p().cast()
    }

    // DCHECK(Is##Name());
    pub unsafe fn as_own_constant_double_property(&self) -> Ptr<OwnConstantDoublePropertyDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_own_constant_element(&self) -> Ptr<OwnConstantElementDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_protector(&self) -> Ptr<ProtectorDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_prototype_property(&self) -> Ptr<PrototypePropertyDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_stable_map(&self) -> Ptr<StableMapDependency> { self.p().cast() }

    // DCHECK(Is##Name());
    pub unsafe fn as_transition(&self) -> Ptr<TransitionDependency> { self.p().cast() }
}

impl CompilationDependencies {
    /// For each given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn depend_on_stable_prototype_chains(
        &self,
        receiver_maps: Ptr<ZoneVector<MapRef>>,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        for receiver_map in rt::values(receiver_maps.begin(), receiver_maps.end()) {
            self.depend_on_stable_prototype_chain(receiver_map, start, last_prototype);
        }
    }

    /// For the given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn depend_on_stable_prototype_chain(
        &self,
        mut receiver_map: MapRef,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        if receiver_map.is_primitive_map() {
            // Perform the implicit ToObject for primitives here.
            // Implemented according to ES6 section 7.3.2 GetV (V, P).
            // Note: Keep sync'd with AccessInfoFactory::compute_property_access_info.
            let constructor = self.broker.target_native_context().get_constructor_function(self.broker, receiver_map);
            receiver_map = constructor.value().initial_map(self.broker);
        }
        if matches!(start, WhereToStart::StartAtReceiver) {
            self.depend_on_stable_map(receiver_map);
        }
        let mut map = receiver_map;
        loop {
            let proto = map.prototype(self.broker);
            if !proto.is_js_object() {
                let _cmp = matches!(proto.map(self.broker).oddball_type(self.broker), OddballType::Null);
                rt::check!(_cmp, v8_fatal, c"proto.map(broker_).oddball_type(broker_) == OddballType::kNull");
                break;
            }
            map = proto.map(self.broker);
            self.depend_on_stable_map(map);
            if last_prototype.has_value() && proto.equals(last_prototype.deref().base.base.base) {
                break;
            }
        }
    }

    /// Like depend_on_elements_kind but also applies to all nested allocation sites.
    pub unsafe fn depend_on_elements_kinds(&self, site: AllocationSiteRef) {
        let mut current = site;
        loop {
            self.depend_on_elements_kind(current);
            if !current.nested_site(self.broker).is_allocation_site() {
                break;
            }
            current = current.nested_site(self.broker).as_allocation_site();
        }
        check_eq!(current.nested_site(self.broker).as_smi(), 0, c"current.nested_site(broker_).AsSmi() == 0");
    }

    pub unsafe fn depend_on_consistent_js_function_view(&self, function: JSFunctionRef) {
        self.record_dependency(self.zone.make(ConsistentJSFunctionViewDependency::new(function)).cast());
    }

    /// Record the assumption that slack tracking for {map} doesn't change during
    /// compilation. This gives no guarantees about slack tracking changes after
    /// the compilation is finished (ie, it Validates the dependency, but doesn't
    /// Install anything).
    pub unsafe fn depend_on_no_slack_tracking_change(&self, map: MapRef) {
        if map.construction_counter() == 0 {
            return;
        }
        self.record_dependency(self.zone.make(NoSlackTrackingChangeDependency::new(map)).cast());
    }
}

impl SlackTrackingPrediction {
    pub unsafe fn construct(&self, initial_map: MapRef, instance_size: i32) {
        self.m().instance_size = instance_size;
        self.m().inobject_property_count =
            (instance_size >> TAGGED_SIZE_LOG2) - initial_map.get_in_object_properties_start_in_words() as i32;
    }
}

impl CompilationDependencies {
    /// Predict the final instance size for {function}'s initial map and record
    /// the assumption that this prediction is correct. In addition, register
    /// the initial map dependency. This method returns the {function}'s the
    /// predicted minimum slack instance size count (wrapped together with
    /// the corresponding in-object property count for convenience).
    pub unsafe fn depend_on_initial_map_instance_size_prediction(
        &self,
        function: JSFunctionRef,
    ) -> SlackTrackingPrediction {
        let initial_map = self.depend_on_initial_map(function);
        let instance_size = function.initial_map_instance_size_with_min_slack(self.broker);
        // Currently, we always install the prediction dependency. If this turns out
        // to be too expensive, we can only install the dependency if slack
        // tracking is active.
        self.record_dependency(
            self.zone.make(InitialMapInstanceSizePredictionDependency::new(function, instance_size)).cast(),
        );
        check_le!(
            instance_size,
            function.initial_map(self.broker).instance_size(),
            c"instance_size <= function.initial_map(broker_).instance_size()"
        );
        rt::local!(v = SlackTrackingPrediction::construct(initial_map, instance_size));
        *v
    }

    // The methods below allow for gathering dependencies without actually
    // recording them. They can be recorded at a later time via record_dependency
    // (or they can be ignored).

    /// Gather the assumption that {target_map} can be transitioned to, i.e., that
    /// it does not become deprecated.
    pub unsafe fn transition_dependency_off_the_record(&self, target_map: MapRef) -> Ptr<CompilationDependency> {
        if target_map.can_be_deprecated() {
            self.zone.make(TransitionDependency::new(target_map)).cast()
        } else {
            Ptr::null()
        }
    }

    /// Gather the assumption that the field representation of a field does not
    /// change. The field is identified by the arguments.
    pub unsafe fn field_representation_dependency_off_the_record(
        &self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) -> Ptr<CompilationDependency> {
        self.zone.make(FieldRepresentationDependency::new(map, owner, descriptor, representation)).cast()
    }

    /// Gather the assumption that the field type of a field does not change. The
    /// field is identified by the arguments.
    pub unsafe fn field_type_dependency_off_the_record(
        &self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        type_: ObjectRef,
    ) -> Ptr<CompilationDependency> {
        self.zone.make(FieldTypeDependency::new(map, owner, descriptor, type_)).cast()
    }

    pub unsafe fn depend_on_field_representation(
        &self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) {
        self.record_dependency(
            self.zone.make(FieldRepresentationDependency::new(map, owner, descriptor, representation)).cast(),
        );
    }
}
