// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compilation-dependencies.cc, src/compiler/compilation-dependencies.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{sort_e71b, sort_ff75};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::src::base::hashing::{hash_combine, hash_value_usize};
use crate::src::base::hashmap::TemplateHashMapImpl_c966;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{
    WhereToStart, garbage_collection_reason, kAcquireLoad, kStartAtReceiver, kTaggedSizeLog2,
};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ContextCellRef, ContextRef, HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NameRef,
    NativeContextRef, ObjectRef, ObjectRef_Hash, OptionalJSObjectRef, OptionalMapRef,
    OptionalMapRef_ArrowOperatorHelper, OptionalObjectRef_ArrowOperatorHelper, PropertyCellRef, ScopeInfoRef,
    oddball_type,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_PropertyCell};
use crate::src::copies::base::flags::{Flags_DependencyGroup_u32, GCFlags};
use crate::src::copies::base::hashing::{
    hash_combine_CompilationDependencyKind_usize, hash_combine_usize, hash_combine_usize_State, hash_combine_usize_i32,
    hash_combine_usize_i32_Kind, hash_combine_usize_i32_bool_usize, hash_combine_usize_i32_usize,
    hash_combine_usize_u32_usize, hash_combine_usize_usize_usize_i32, hash_combine_usize_usize_usize_usize,
};
use crate::src::copies::base::logging::{CmpEQImpl_0fd6, CmpEQImpl_478f, CmpEQImpl_OddballType_OddballType};
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_fc21, op_ne___hash_const_iterator_fc21_ref};
use crate::src::copies::lib::__optional::optional::{optional_Tagged_Object, optional_const_CompilationDependency_ptr};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_12b74,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4, endl_i8_char_traits_i8,
    op_shl_StdoutStream_0d85, op_shl_StdoutStream_Handle_JSObject_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0,
};
use crate::src::copies::lib::__vector::vector::{vector_1de1, vector_const_CompilationDependency_ptr};
use crate::src::copies::lib::unordered_set::unordered_set_d5ea;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Name,
    DirectHandle_PropertyCell, DirectHandle_bff9, Handle_7125, Handle_Code, Handle_HeapObject, Handle_Map,
    Handle_Object, handle_JSObject, handle_Map,
};
use crate::src::handles::maybe_handles::MaybeHandle_JSObject;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_AccessorPair_Object_Tagged, Cast_HeapNumber_Object_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSObject_HeapObject_Tagged,
};
use crate::src::objects::contexts::{Context, ContextCell_State};
use crate::src::objects::dependent_code::{DependentCode, DependentCode_DependencyGroup};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::Dictionary_NameDictionary_67b6;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::hash_table::HashTable_NameDictionary_bcd9;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsAccessorPair, IsHeapNumber, IsJSObject_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::ACCESSOR_GETTER;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyCellType, PropertyConstness, PropertyKind, Representation, property_cell_type, property_constness,
    property_kind,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_NameDictionary, Tagged_Object};
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneUnorderedSet_12a3, ZoneVector_MapRef};
use std::mem::offset_of;

impl CompilationDependencies {
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).broker_ = broker;
        ZoneUnorderedSet_12a3::ctor(&raw mut (*this).dependencies_, zone, 0);
        JSHeapBroker::set_dependencies(broker, this);
    }
}

pub type CompilationDependencyKind = u32;
pub const kConsistentJSFunctionView: CompilationDependencyKind = 0;
pub const kConstantInDictionaryPrototypeChain: CompilationDependencyKind = 1;
pub const kElementsKind: CompilationDependencyKind = 2;
pub const kEmptyContextExtension: CompilationDependencyKind = 3;
pub const kFieldConstness: CompilationDependencyKind = 4;
pub const kFieldRepresentation: CompilationDependencyKind = 5;
pub const kFieldType: CompilationDependencyKind = 6;
pub const kGlobalProperty: CompilationDependencyKind = 7;
pub const kInitialMap: CompilationDependencyKind = 8;
pub const kInitialMapInstanceSizePrediction: CompilationDependencyKind = 9;
pub const kNoSlackTrackingChange: CompilationDependencyKind = 10;
pub const kOwnConstantDataProperty: CompilationDependencyKind = 11;
pub const kOwnConstantDoubleProperty: CompilationDependencyKind = 12;
pub const kOwnConstantDictionaryProperty: CompilationDependencyKind = 13;
pub const kOwnConstantElement: CompilationDependencyKind = 14;
pub const kProtector: CompilationDependencyKind = 15;
pub const kPrototypeProperty: CompilationDependencyKind = 16;
pub const kContextCell: CompilationDependencyKind = 17;
pub const kStableMap: CompilationDependencyKind = 18;
pub const kTransition: CompilationDependencyKind = 19;
pub const kObjectSlotValue: CompilationDependencyKind = 20;

pub unsafe fn CompilationDependencyKindToString(kind: CompilationDependencyKind) -> *const i8 {
    *(CompilationDependencyKindToString_names.p() as *const *const i8).offset(kind as isize)
}

pub static CompilationDependencyKindToString_names: rt::Const<[*const i8; 21]> = rt::Const::new([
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
pub struct CompilationDependency_vtable {
    pub IsValid: unsafe fn(*const CompilationDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const CompilationDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const CompilationDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const CompilationDependency) -> usize,
    pub Equals: unsafe fn(*const CompilationDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependency {
    pub vptr: *const rt::Table,
    pub kind: CompilationDependencyKind,
}

pub static CompilationDependency_VTABLE: rt::Const<(rt::VTable<CompilationDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationDependency_vtable {
            IsValid: |p0, p1| rt::pure_virtual(),
            PrepareInstall: CompilationDependency::PrepareInstall,
            Install: |p0, p1, p2| rt::pure_virtual(),
            Hash: |p0| rt::pure_virtual(),
            Equals: |p0, p1| rt::pure_virtual(),
        },
    },));

impl CompilationDependency {
    #[inline]
    pub unsafe fn new(kind: CompilationDependencyKind) -> Self {
        Self { vptr: &raw const CompilationDependency_VTABLE.0.0.slots as *const rt::Table, kind }
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, broker: *mut JSHeapBroker) {}

    #[inline]
    pub unsafe fn ToString(this: *const Self) -> *const i8 { CompilationDependencyKindToString((*this).kind) }
}

impl CompilationDependencies_CompilationDependencyHash {
    pub unsafe fn call(this: *const Self, dep: *const CompilationDependency) -> usize {
        hash_combine_CompilationDependencyKind_usize(
            (*dep).kind,
            &((**(dep as *const *const CompilationDependency_vtable)).Hash)(dep),
        )
    }
}

impl CompilationDependencies_CompilationDependencyEqual {
    pub unsafe fn call(
        this: *const Self,
        lhs: *const CompilationDependency,
        rhs: *const CompilationDependency,
    ) -> bool {
        (*lhs).kind as i32 == (*rhs).kind as i32
            && ((**(lhs as *const *const CompilationDependency_vtable)).Equals)(lhs, rhs)
    }
}

// Dependencies can only be fully deduplicated immediately prior to
// installation (because PrepareInstall may create the object on which the dep
// will be installed). We gather and dedupe deps in this class, and install
// them from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies {
    pub deps_: TemplateHashMapImpl_c966,
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        TemplateHashMapImpl_c966::ctor(
            &raw mut (*this).deps_,
            8,
            PendingDependencies_HandleValueEqual { _empty: 0 },
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
    }

    #[inline]
    pub unsafe fn Register(this: *mut Self, object: Handle_7125, group: DependentCode_DependencyGroup) {
        // InstructionStream, which are per-local Isolate, cannot depend on objects
        // in the shared or RO heaps. Shared and RO heap dependencies are designed
        // to never invalidate assumptions. E.g., maps for shared structs do not
        // have transitions or change the shape of their fields. See
        // DependentCode::DeoptimizeDependencyGroups for corresponding DCHECK.
        if HeapLayout::InWritableSharedSpace(object.op_deref().base)
            || HeapLayout::InReadOnlySpace(object.op_deref().base)
        {
            return;
        }
        Flags_DependencyGroup_u32::op_or_assign(
            &raw mut (*TemplateHashMapImpl_c966::LookupOrInsert(
                &raw mut (*this).deps_,
                &raw const object,
                Self::HandleValueHash(this, DirectHandle_bff9::new_62b9(object)),
            ))
            .value,
            group,
        );
    }

    #[inline]
    pub unsafe fn InstallAll(this: *mut Self, isolate: *mut Isolate, code: Handle_Code) {
        if (*v8_flags.p()).predictable.to_bool() {
            Self::InstallAllPredictable(this, isolate, code);
            return;
        }
        // With deduplication done we no longer rely on the object address for
        // hashing.
        let mut entry = TemplateHashMapImpl_c966::Start(&raw const (*this).deps_);
        while !entry.is_null() {
            DependentCode::InstallDependency(isolate, code, (*entry).key, (*entry).value);
            entry = TemplateHashMapImpl_c966::Next(&raw const (*this).deps_, entry);
        }
        TemplateHashMapImpl_c966::Invalidate(&raw mut (*this).deps_);
    }

    #[inline]
    pub unsafe fn InstallAllPredictable(this: *mut Self, isolate: *mut Isolate, code: Handle_Code) {
        rt::check!((*v8_flags.p()).predictable.to_bool(), V8_Fatal, c"v8_flags.predictable");
        // First, guarantee predictable iteration order.
        let mut entries = vector_1de1::new();
        let _entries = rt::guard(&raw mut entries);
        vector_1de1::reserve(&raw mut entries, TemplateHashMapImpl_c966::occupancy(&raw const (*this).deps_) as usize);
        let mut entry = TemplateHashMapImpl_c966::Start(&raw const (*this).deps_);
        while !entry.is_null() {
            vector_1de1::push_back(&raw mut entries, &raw const entry as *const *const TemplateHashMapEntry_d008);
            entry = TemplateHashMapImpl_c966::Next(&raw const (*this).deps_, entry);
        }
        sort_e71b(
            vector_1de1::begin(&raw mut entries),
            vector_1de1::end(&raw mut entries),
            PendingDependencies_InstallAllPredictable_Lambda { _empty: 0 },
        );
        // With deduplication done we no longer rely on the object address for
        // hashing.
        for entry in rt::values(vector_1de1::begin(&raw mut entries).__i_, vector_1de1::end(&raw mut entries).__i_) {
            DependentCode::InstallDependency(isolate, code, (*entry).key, (*entry).value);
        }
        TemplateHashMapImpl_c966::Invalidate(&raw mut (*this).deps_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies_InstallAllPredictable_Lambda {
    pub _empty: u8,
}

impl PendingDependencies_InstallAllPredictable_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: *const TemplateHashMapEntry_d008,
        rhs: *const TemplateHashMapEntry_d008,
    ) -> bool {
        HeapObject::ptr((*lhs).key.op_arrow().base.op_arrow()) < HeapObject::ptr((*rhs).key.op_arrow().base.op_arrow())
    }
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn HandleValueHash(this: *mut Self, handle: DirectHandle_bff9) -> u32 {
        hash_value_usize(HeapObject::ptr(handle.op_arrow().op_arrow().base.op_arrow())) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies_HandleValueEqual {
    pub _empty: u8,
}

impl PendingDependencies_HandleValueEqual {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, lhs: DirectHandle_bff9, rhs: Handle_7125) -> bool {
        hash1 == hash2 && lhs.is_identical_to_dcc2(rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapDependency_vtable {
    pub IsValid: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const InitialMapDependency) -> usize,
    pub Equals: unsafe fn(*const InitialMapDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapDependency {
    pub base: CompilationDependency,
    pub function_: JSFunctionRef,
    pub initial_map_: MapRef,
}

pub static InitialMapDependency_VTABLE: rt::Const<(rt::VTable<InitialMapDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InitialMapDependency_vtable {
            IsValid: InitialMapDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: InitialMapDependency::Install,
            Hash: InitialMapDependency::Hash,
            Equals: InitialMapDependency::Equals,
        },
    },));

impl InitialMapDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, function: JSFunctionRef, initial_map: MapRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(kInitialMap), function_: function, initial_map_: initial_map };
        this.base.vptr = &raw const InitialMapDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let function = DirectHandle_JSFunction::new_JSFunction(JSFunctionRef::object(&raw const (*this).function_));
        JSFunction::has_initial_map(function.op_arrow().op_arrow().op_arrow())
            && JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow())
                .base
                .base
                .op_eq_1_usize(MapRef::object(&raw const (*this).initial_map_).op_deref().base.base)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_Map(MapRef::object(&raw const (*this).initial_map_)),
            DependentCode::kInitialMapChangedGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine(h.call((*this).function_.base.base.base.base), h.call((*this).initial_map_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsInitialMap(that);
        ObjectRef::equals(&raw const (*this).function_.base.base.base.base, (*zat).function_.base.base.base.base)
            && ObjectRef::equals(&raw const (*this).initial_map_.base.base, (*zat).initial_map_.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypePropertyDependency_vtable {
    pub IsValid: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const PrototypePropertyDependency) -> usize,
    pub Equals: unsafe fn(*const PrototypePropertyDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypePropertyDependency {
    pub base: CompilationDependency,
    pub function_: JSFunctionRef,
    pub prototype_: ObjectRef,
}

pub static PrototypePropertyDependency_VTABLE: rt::Const<(rt::VTable<PrototypePropertyDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrototypePropertyDependency_vtable {
            IsValid: PrototypePropertyDependency::IsValid,
            PrepareInstall: PrototypePropertyDependency::PrepareInstall,
            Install: PrototypePropertyDependency::Install,
            Hash: PrototypePropertyDependency::Hash,
            Equals: PrototypePropertyDependency::Equals,
        },
    },));

impl PrototypePropertyDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, function: JSFunctionRef, prototype: ObjectRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(kPrototypeProperty), function_: function, prototype_: prototype };
        this.base.vptr = &raw const PrototypePropertyDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let function = DirectHandle_JSFunction::new_JSFunction(JSFunctionRef::object(&raw const (*this).function_));
        JSFunction::has_prototype_slot(function.op_arrow().op_arrow().op_arrow())
            && JSFunction::has_instance_prototype(function.op_arrow().op_arrow().op_arrow())
            && !JSFunction::PrototypeRequiresRuntimeLookup(function.op_arrow().op_arrow().op_arrow())
            && JSFunction::instance_prototype(function.op_arrow().op_arrow().op_arrow())
                .base
                .base
                .op_eq_1_usize(ObjectRef::object(&raw const (*this).prototype_).op_deref().base)
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, broker: *mut JSHeapBroker) {
        let function = DirectHandle_JSFunction::new_JSFunction(JSFunctionRef::object(&raw const (*this).function_));
        if !JSFunction::has_initial_map(function.op_arrow().op_arrow().op_arrow()) {
            JSFunction::EnsureHasInitialMap(JSHeapBroker::isolate(broker), function);
        }
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let function = DirectHandle_JSFunction::new_JSFunction(JSFunctionRef::object(&raw const (*this).function_));
        rt::check!(
            JSFunction::has_initial_map(function.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"function->has_initial_map()"
        );
        let initial_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()),
            JSHeapBroker::isolate(broker),
        );
        PendingDependencies::Register(deps, Handle_7125::new_Map(initial_map), DependentCode::kInitialMapChangedGroup);
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine(h.call((*this).function_.base.base.base.base), h.call((*this).prototype_))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsPrototypeProperty(that);
        ObjectRef::equals(&raw const (*this).function_.base.base.base.base, (*zat).function_.base.base.base.base)
            && ObjectRef::equals(&raw const (*this).prototype_, (*zat).prototype_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableMapDependency_vtable {
    pub IsValid: unsafe fn(*const StableMapDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const StableMapDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const StableMapDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const StableMapDependency) -> usize,
    pub Equals: unsafe fn(*const StableMapDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableMapDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
}

pub static StableMapDependency_VTABLE: rt::Const<(rt::VTable<StableMapDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StableMapDependency_vtable {
            IsValid: StableMapDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: StableMapDependency::Install,
            Hash: StableMapDependency::Hash,
            Equals: StableMapDependency::Equals,
        },
    },));

impl StableMapDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kStableMap), map_: map };
        this.base.vptr = &raw const StableMapDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        // TODO(v8:11670): Consider turn this back into a CHECK inside the
        // constructor and DependOnStableMap, if possible in light of concurrent
        // heap state modifications.
        !Map::is_dictionary_map(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow())
            && Map::is_stable(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_Map(MapRef::object(&raw const (*this).map_)),
            DependentCode::kPrototypeCheckGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).map_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsStableMap(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInDictionaryPrototypeChainDependency_vtable {
    pub IsValid: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker),
    pub Install:
        unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency) -> usize,
    pub Equals: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInDictionaryPrototypeChainDependency {
    pub base: CompilationDependency,
    pub receiver_map_: MapRef,
    pub property_name_: NameRef,
    pub constant_: ObjectRef,
    pub kind_: PropertyKind,
}

pub static ConstantInDictionaryPrototypeChainDependency_VTABLE: rt::Const<(
    rt::VTable<ConstantInDictionaryPrototypeChainDependency_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantInDictionaryPrototypeChainDependency_vtable {
        IsValid: ConstantInDictionaryPrototypeChainDependency::IsValid,
        PrepareInstall: |p0, p1| unsafe {
            CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
        },
        Install: ConstantInDictionaryPrototypeChainDependency::Install,
        Hash: ConstantInDictionaryPrototypeChainDependency::Hash,
        Equals: ConstantInDictionaryPrototypeChainDependency::Equals,
    },
},));

impl ConstantInDictionaryPrototypeChainDependency {
    #[inline]
    pub unsafe fn new(receiver_map: MapRef, property_name: NameRef, constant: ObjectRef, kind: PropertyKind) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kConstantInDictionaryPrototypeChain),
            receiver_map_: receiver_map,
            property_name_: property_name,
            constant_: constant,
            kind_: kind,
        };
        this.base.vptr = &raw const ConstantInDictionaryPrototypeChainDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // Checks that |constant_| is still the value of accessing |property_name_|
    // starting at |receiver_map_|.
    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Self::GetHolderIfValid(this, broker).base.is_null()
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let isolate = JSHeapBroker::isolate(broker);
        let holder = DirectHandle_JSObject::new_JSObject(Self::GetHolderIfValid(this, broker).ToHandleChecked());
        let mut map = MapRef::object(&raw const (*this).receiver_map_);
        while Map::prototype(map.op_arrow().op_arrow()).base.base.op_ne_1_usize(holder.op_deref().base.base) {
            map = handle_Map(HeapObject::map(Map::prototype(map.op_arrow().op_arrow()).base.op_arrow()), isolate);
            PendingDependencies::Register(deps, Handle_7125::new_Map(map), DependentCode::kPrototypeCheckGroup);
        }
        PendingDependencies::Register(
            deps,
            Handle_7125::new_Map(handle_Map(
                HeapObject::map(Map::prototype(map.op_arrow().op_arrow()).base.op_arrow()),
                isolate,
            )),
            DependentCode::kPrototypeCheckGroup,
        );
    }

    // If the dependency is still valid, returns holder of the constant. Otherwise
    // returns null.
    // TODO(neis) Currently, invoking IsValid and then Install duplicates the call
    // to GetHolderIfValid. Instead, consider letting IsValid change the state
    // (and store the holder), or merge IsValid and Install.
    #[inline]
    pub unsafe fn GetHolderIfValid(this: *const Self, broker: *mut JSHeapBroker) -> MaybeHandle_JSObject {
        let mut isolate = JSHeapBroker::isolate(broker);
        let mut prototype = Map::prototype(MapRef::object(&raw const (*this).receiver_map_).op_arrow().op_arrow()).base;
        let try_load = ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_Lambda {
            this_: this,
            isolate: &raw mut isolate,
        };
        // TODO(jkummerow): Consider supporting Wasm structs in this loop (by
        // skipping over them) if that becomes a relevant use case.
        while IsJSObject_Tagged_HeapObject(prototype) {
            // We only care about JSObjects because that's the only type of holder
            // (and types of prototypes on the chain to the holder) that
            // AccessInfoFactory::ComputePropertyAccessInfo allows.
            let object = Cast_JSObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug());
            rt::check!(
                !JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver),
                V8_Fatal,
                c"!object->HasFastProperties()"
            );
            let result =
                ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_Lambda::call_Tagged_NameDictionary(
                    &raw const try_load,
                    JSReceiver::property_dictionary(object.op_arrow() as *const JSReceiver),
                );
            if result == constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundCorrect {
                return MaybeHandle_JSObject::new_JSObject(handle_JSObject(object, isolate));
            } else if result == constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect {
                return MaybeHandle_JSObject::new();
            }
            // In case of kNotFound, continue walking up the chain.
            prototype = Map::prototype(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow()).base;
        }
        MaybeHandle_JSObject::new()
    }
}

pub type ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_ValidationResult = i32;
pub mod constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result {
    pub const kFoundCorrect: i32 = 0;
    pub const kFoundIncorrect: i32 = 1;
    pub const kNotFound: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_Lambda {
    pub this_: *const ConstantInDictionaryPrototypeChainDependency,
    pub isolate: *mut *mut Isolate,
}

impl ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_NameDictionary(
        this: *const Self,
        dictionary: Tagged_NameDictionary,
    ) -> ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_ValidationResult {
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow()).base.base.base,
            *(*this).isolate,
            DirectHandle_Name::new_Name(NameRef::object(&raw const (*(*this).this_).property_name_)),
        );
        if entry.is_not_found() {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kNotFound;
        }
        let details = Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow()).base.base, entry);
        if details.constness() != property_constness::kConst {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
        }
        let dictionary_value =
            Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow()).base.base, entry);
        let mut value = Tagged_Object::new();
        // We must be able to detect the case that the property |property_name_|
        // of |holder_| was originally a plain function |constant_| (when creating
        // this dependency) and has since become an accessor whose getter is
        // |constant_|. Therefore, we cannot just look at the property kind of
        // |details|, because that reflects the current situation, not the one
        // when creating this dependency.
        if details.kind() != (*(*this).this_).kind_ {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
        }
        if (*(*this).this_).kind_ == property_kind::kAccessor {
            if !IsAccessorPair(dictionary_value) {
                return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
            }
            // Only supporting loading at the moment, so we only ever want the
            // getter.
            value = AccessorPair::get(
                Cast_AccessorPair_Object_Tagged(dictionary_value, SourceLocation::CurrentIfDebug()).op_arrow(),
                ACCESSOR_GETTER,
            );
        } else {
            value = dictionary_value;
        }
        if value.base.op_eq_1_usize(ObjectRef::object(&raw const (*(*this).this_).constant_).op_deref().base) {
            constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundCorrect
        } else {
            constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect
        }
    }
}

impl ConstantInDictionaryPrototypeChainDependency {
    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_usize_usize_i32(
            h.call((*this).receiver_map_.base.base),
            &h.call((*this).property_name_.base.base),
            &h.call((*this).constant_),
            &{ (*this).kind_ },
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsConstantInDictionaryPrototypeChain(that);
        ObjectRef::equals(&raw const (*this).receiver_map_.base.base, (*zat).receiver_map_.base.base)
            && ObjectRef::equals(&raw const (*this).property_name_.base.base, (*zat).property_name_.base.base)
            && ObjectRef::equals(&raw const (*this).constant_, (*zat).constant_)
            && (*this).kind_ == (*zat).kind_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDataPropertyDependency_vtable {
    pub IsValid: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const OwnConstantDataPropertyDependency) -> usize,
    pub Equals: unsafe fn(*const OwnConstantDataPropertyDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDataPropertyDependency {
    pub base: CompilationDependency,
    pub broker_: *mut JSHeapBroker,
    pub holder_: JSObjectRef,
    pub map_: MapRef,
    pub index_: FieldIndex,
    pub value_: ObjectRef,
}

pub static OwnConstantDataPropertyDependency_VTABLE: rt::Const<
    (rt::VTable<OwnConstantDataPropertyDependency_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDataPropertyDependency_vtable {
        IsValid: OwnConstantDataPropertyDependency::IsValid,
        PrepareInstall: |p0, p1| unsafe {
            CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
        },
        Install: OwnConstantDataPropertyDependency::Install,
        Hash: OwnConstantDataPropertyDependency::Hash,
        Equals: OwnConstantDataPropertyDependency::Equals,
    },
},));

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
            base: CompilationDependency::new(kOwnConstantDataProperty),
            broker_: broker,
            holder_: holder,
            map_: map,
            index_: index,
            value_: value,
        };
        this.base.vptr = &raw const OwnConstantDataPropertyDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(
            &raw const (*JSObjectRef::object(&raw const (*this).holder_).op_arrow().op_arrow()).base.base,
        )
        .base
        .base
        .op_ne_1_usize(MapRef::object(&raw const (*this).map_).op_deref().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), (*this).broker_);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Map change detected in ".as_ptr() as *const [i8; 24]), JSObjectRef::object(&raw const (*this).holder_)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 472), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        let current_value = JSObject::RawFastPropertyAt(
            JSObjectRef::object(&raw const (*this).holder_).op_arrow().op_arrow(),
            (*this).index_,
        )
        .base;
        let used_value: Tagged_Object = ObjectRef::object(&raw const (*this).value_).op_deref();
        if current_value.base.op_ne_1_usize(used_value.base) {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                        JSHeapBroker::Trace(t_4.p(), (*this).broker_);
                        t_4.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Constant property value changed in ".as_ptr() as *const [i8; 36]), JSObjectRef::object(&raw const (*this).holder_)), c" at FieldIndex ".as_ptr() as *const [i8; 16]), (*this).index_.property_index()), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 481), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_usize_usize_usize(
            h.call((*this).holder_.base.base.base),
            &h.call((*this).map_.base.base),
            &(*this).index_.bit_field(),
            &h.call((*this).value_),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsOwnConstantDataProperty(that);
        ObjectRef::equals(&raw const (*this).holder_.base.base.base, (*zat).holder_.base.base.base)
            && ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).index_.op_eq((*zat).index_)
            && ObjectRef::equals(&raw const (*this).value_, (*zat).value_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDoublePropertyDependency_vtable {
    pub IsValid: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const OwnConstantDoublePropertyDependency) -> usize,
    pub Equals: unsafe fn(*const OwnConstantDoublePropertyDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDoublePropertyDependency {
    pub base: CompilationDependency,
    pub broker_: *mut JSHeapBroker,
    pub holder_: JSObjectRef,
    pub map_: MapRef,
    pub index_: FieldIndex,
    pub value_: Float64,
}

pub static OwnConstantDoublePropertyDependency_VTABLE: rt::Const<(
    rt::VTable<OwnConstantDoublePropertyDependency_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDoublePropertyDependency_vtable {
        IsValid: OwnConstantDoublePropertyDependency::IsValid,
        PrepareInstall: |p0, p1| unsafe {
            CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
        },
        Install: OwnConstantDoublePropertyDependency::Install,
        Hash: OwnConstantDoublePropertyDependency::Hash,
        Equals: OwnConstantDoublePropertyDependency::Equals,
    },
},));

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
            base: CompilationDependency::new(kOwnConstantDoubleProperty),
            broker_: broker,
            holder_: holder,
            map_: map,
            index_: index,
            value_: value,
        };
        this.base.vptr = &raw const OwnConstantDoublePropertyDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(
            &raw const (*JSObjectRef::object(&raw const (*this).holder_).op_arrow().op_arrow()).base.base,
        )
        .base
        .base
        .op_ne_1_usize(MapRef::object(&raw const (*this).map_).op_deref().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), (*this).broker_);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Map change detected in ".as_ptr() as *const [i8; 24]), JSObjectRef::object(&raw const (*this).holder_)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 526), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        let current_value = JSObject::RawFastPropertyAt(
            JSObjectRef::object(&raw const (*this).holder_).op_arrow().op_arrow(),
            (*this).index_,
        )
        .base;
        let used_value = (*this).value_;
        // Compare doubles by bit pattern.
        if !IsHeapNumber(current_value)
            || HeapNumber::value_as_bits(
                Cast_HeapNumber_Object_Tagged(current_value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) != used_value.get_bits()
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                        JSHeapBroker::Trace(t_4.p(), (*this).broker_);
                        t_4.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Constant Double property value changed in ".as_ptr() as *const [i8; 43]), JSObjectRef::object(&raw const (*this).holder_)), c" at FieldIndex ".as_ptr() as *const [i8; 16]), (*this).index_.property_index()), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 539), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_usize_usize_usize(
            h.call((*this).holder_.base.base.base),
            &h.call((*this).map_.base.base),
            &(*this).index_.bit_field(),
            &(*this).value_.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsOwnConstantDoubleProperty(that);
        ObjectRef::equals(&raw const (*this).holder_.base.base.base, (*zat).holder_.base.base.base)
            && ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).index_.op_eq((*zat).index_)
            && (*this).value_.get_bits() == (*zat).value_.get_bits()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDictionaryPropertyDependency_vtable {
    pub IsValid: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const OwnConstantDictionaryPropertyDependency) -> usize,
    pub Equals: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDictionaryPropertyDependency {
    pub base: CompilationDependency,
    pub holder_: JSObjectRef,
    pub map_: MapRef,
    pub index_: InternalIndex,
    pub value_: ObjectRef,
}

pub static OwnConstantDictionaryPropertyDependency_VTABLE: rt::Const<(
    rt::VTable<OwnConstantDictionaryPropertyDependency_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDictionaryPropertyDependency_vtable {
        IsValid: OwnConstantDictionaryPropertyDependency::IsValid,
        PrepareInstall: |p0, p1| unsafe {
            CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
        },
        Install: OwnConstantDictionaryPropertyDependency::Install,
        Hash: OwnConstantDictionaryPropertyDependency::Hash,
        Equals: OwnConstantDictionaryPropertyDependency::Equals,
    },
},));

impl OwnConstantDictionaryPropertyDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, holder: JSObjectRef, index: InternalIndex, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kOwnConstantDictionaryProperty),
            holder_: holder,
            map_: HeapObjectRef::map(&raw const holder.base.base, broker),
            index_: index,
            value_: value,
        };
        this.base.vptr = &raw const OwnConstantDictionaryPropertyDependency_VTABLE.0.0.slots as *const rt::Table;
        // We depend on map() being cached.
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(
            &raw const (*JSObjectRef::object(&raw const (*this).holder_).op_arrow().op_arrow()).base.base,
        )
        .base
        .base
        .op_ne_1_usize(MapRef::object(&raw const (*this).map_).op_deref().base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Map change detected in ".as_ptr() as *const [i8; 24]), JSObjectRef::object(&raw const (*this).holder_)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 589), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        let mut maybe_value = JSObject::DictionaryPropertyAt(
            DirectHandle_JSObject::new_JSObject(JSObjectRef::object(&raw const (*this).holder_)),
            (*this).index_,
            Isolate::heap(JSHeapBroker::isolate(broker)),
        );
        if !maybe_value.to_bool() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_12b74(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                        JSHeapBroker::Trace(t_4.p(), broker);
                        t_4.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), JSObjectRef::object(&raw const (*this).holder_)), c"has a value that might not safe to read at index ".as_ptr() as *const [i8; 50]), (*this).index_.as_int()), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 600), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        let this_5 = &raw const (*optional_Tagged_Object::op_deref(&raw mut maybe_value)).base;
        let a_6 = ObjectRef::object(&raw const (*this).value_).op_deref().base;
        if (*this_5).op_ne_1_usize(a_6) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_7, StdoutStream);
                    rt::temp!(t_8, string);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(op_shl_StdoutStream_Handle_JSObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_7.live(), {
                        JSHeapBroker::Trace(t_8.p(), broker);
                        t_8.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Constant property value changed in ".as_ptr() as *const [i8; 36]), JSObjectRef::object(&raw const (*this).holder_)), c" at InternalIndex ".as_ptr() as *const [i8; 19]), (*this).index_.as_int()), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 608), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_usize_usize_usize(
            h.call((*this).holder_.base.base.base),
            &h.call((*this).map_.base.base),
            &(*this).index_.raw_value(),
            &h.call((*this).value_),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsOwnConstantDictionaryProperty(that);
        ObjectRef::equals(&raw const (*this).holder_.base.base.base, (*zat).holder_.base.base.base)
            && ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).index_.op_eq((*zat).index_)
            && ObjectRef::equals(&raw const (*this).value_, (*zat).value_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsistentJSFunctionViewDependency_vtable {
    pub IsValid: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ConsistentJSFunctionViewDependency) -> usize,
    pub Equals: unsafe fn(*const ConsistentJSFunctionViewDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsistentJSFunctionViewDependency {
    pub base: CompilationDependency,
    pub function_: JSFunctionRef,
}

pub static ConsistentJSFunctionViewDependency_VTABLE: rt::Const<(
    rt::VTable<ConsistentJSFunctionViewDependency_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsistentJSFunctionViewDependency_vtable {
        IsValid: ConsistentJSFunctionViewDependency::IsValid,
        PrepareInstall: |p0, p1| unsafe {
            CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
        },
        Install: ConsistentJSFunctionViewDependency::Install,
        Hash: ConsistentJSFunctionViewDependency::Hash,
        Equals: ConsistentJSFunctionViewDependency::Equals,
    },
},));

impl ConsistentJSFunctionViewDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kConsistentJSFunctionView), function_: function };
        this.base.vptr = &raw const ConsistentJSFunctionViewDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        JSFunctionRef::IsConsistentWithHeapState(&raw const (*this).function_, broker)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).function_.base.base.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsConsistentJSFunctionView(that);
        ObjectRef::equals(&raw const (*this).function_.base.base.base.base, (*zat).function_.base.base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDependency_vtable {
    pub IsValid: unsafe fn(*const TransitionDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const TransitionDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const TransitionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const TransitionDependency) -> usize,
    pub Equals: unsafe fn(*const TransitionDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
}

pub static TransitionDependency_VTABLE: rt::Const<(rt::VTable<TransitionDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TransitionDependency_vtable {
            IsValid: TransitionDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: TransitionDependency::Install,
            Hash: TransitionDependency::Hash,
            Equals: TransitionDependency::Equals,
        },
    },));

impl TransitionDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kTransition), map_: map };
        this.base.vptr = &raw const TransitionDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Map::is_deprecated(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_Map(MapRef::object(&raw const (*this).map_)),
            DependentCode::kTransitionGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).map_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsTransition(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldRepresentationDependency_vtable {
    pub IsValid: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const FieldRepresentationDependency) -> usize,
    pub Equals: unsafe fn(*const FieldRepresentationDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldRepresentationDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
    pub owner_: MapRef,
    pub descriptor_: InternalIndex,
    pub representation_: Representation,
}

pub static FieldRepresentationDependency_VTABLE: rt::Const<(rt::VTable<FieldRepresentationDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldRepresentationDependency_vtable {
            IsValid: FieldRepresentationDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: FieldRepresentationDependency::Install,
            Hash: FieldRepresentationDependency::Hash,
            Equals: FieldRepresentationDependency::Equals,
        },
    },));

impl FieldRepresentationDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex, representation: Representation) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kFieldRepresentation),
            map_: map,
            owner_: owner,
            descriptor_: descriptor,
            representation_: representation,
        };
        this.base.vptr = &raw const FieldRepresentationDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()) {
            return false;
        }
        (*this).representation_.Equals(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()).op_arrow(),
                (*this).descriptor_,
            )
            .representation(),
        )
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(!Map::is_deprecated(owner.op_arrow().op_arrow()), V8_Fatal, c"!owner->is_deprecated()");
        rt::check!(
            (*this).representation_.Equals(
                DescriptorArray::GetDetails(
                    Map::instance_descriptors(owner.op_arrow().op_arrow()).op_arrow(),
                    (*this).descriptor_
                )
                .representation()
            ),
            V8_Fatal,
            c"representation_.Equals(owner->instance_descriptors() ->GetDetails(descriptor_) .representation())"
        );
        PendingDependencies::Register(deps, Handle_7125::new_Map(owner), DependentCode::kFieldRepresentationGroup);
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32_Kind(
            h.call((*this).map_.base.base),
            &(*this).descriptor_.as_int(),
            &(*this).representation_.kind(),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsFieldRepresentation(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).descriptor_.op_eq((*zat).descriptor_)
            && (*this).representation_.Equals((*zat).representation_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeDependency_vtable {
    pub IsValid: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const FieldTypeDependency) -> usize,
    pub Equals: unsafe fn(*const FieldTypeDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
    pub owner_: MapRef,
    pub descriptor_: InternalIndex,
    pub type_: ObjectRef,
}

pub static FieldTypeDependency_VTABLE: rt::Const<(rt::VTable<FieldTypeDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldTypeDependency_vtable {
            IsValid: FieldTypeDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: FieldTypeDependency::Install,
            Hash: FieldTypeDependency::Hash,
            Equals: FieldTypeDependency::Equals,
        },
    },));

impl FieldTypeDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex, type_: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kFieldType),
            map_: map,
            owner_: owner,
            descriptor_: descriptor,
            type_,
        };
        this.base.vptr = &raw const FieldTypeDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()) {
            return false;
        }
        ObjectRef::object(&raw const (*this).type_).op_deref().base.op_eq_1_usize(
            DescriptorArray::GetFieldType(
                Map::instance_descriptors(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()).op_arrow(),
                (*this).descriptor_,
            )
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(!Map::is_deprecated(owner.op_arrow().op_arrow()), V8_Fatal, c"!owner->is_deprecated()");
        let _cmp = CmpEQImpl_478f(
            ObjectRef::object(&raw const (*this).type_).op_deref(),
            DescriptorArray::GetFieldType(
                Map::instance_descriptors(owner.op_arrow().op_arrow()).op_arrow(),
                (*this).descriptor_,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*type_.object() == owner->instance_descriptors()->GetFieldType(descriptor_)");
        PendingDependencies::Register(deps, Handle_7125::new_Map(owner), DependentCode::kFieldTypeGroup);
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32_usize(
            h.call((*this).map_.base.base),
            &(*this).descriptor_.as_int(),
            &h.call((*this).type_),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsFieldType(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).descriptor_.op_eq((*zat).descriptor_)
            && ObjectRef::equals(&raw const (*this).type_, (*zat).type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldConstnessDependency_vtable {
    pub IsValid: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const FieldConstnessDependency) -> usize,
    pub Equals: unsafe fn(*const FieldConstnessDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldConstnessDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
    pub owner_: MapRef,
    pub descriptor_: InternalIndex,
}

pub static FieldConstnessDependency_VTABLE: rt::Const<(rt::VTable<FieldConstnessDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldConstnessDependency_vtable {
            IsValid: FieldConstnessDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: FieldConstnessDependency::Install,
            Hash: FieldConstnessDependency::Hash,
            Equals: FieldConstnessDependency::Equals,
        },
    },));

impl FieldConstnessDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kFieldConstness),
            map_: map,
            owner_: owner,
            descriptor_: descriptor,
        };
        this.base.vptr = &raw const FieldConstnessDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()) {
            return false;
        }
        property_constness::kConst
            == DescriptorArray::GetDetails(
                Map::instance_descriptors(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()).op_arrow(),
                (*this).descriptor_,
            )
            .constness()
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(!Map::is_deprecated(owner.op_arrow().op_arrow()), V8_Fatal, c"!owner->is_deprecated()");
        let _cmp = CmpEQImpl_0fd6(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(owner.op_arrow().op_arrow()).op_arrow(),
                (*this).descriptor_,
            )
            .constness(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"PropertyConstness::kConst == owner->instance_descriptors()->GetDetails(descriptor_).constness()"
        );
        PendingDependencies::Register(deps, Handle_7125::new_Map(owner), DependentCode::kFieldConstGroup);
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32(h.call((*this).map_.base.base), &(*this).descriptor_.as_int())
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsFieldConstness(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
            && (*this).descriptor_.op_eq((*zat).descriptor_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalPropertyDependency_vtable {
    pub IsValid: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const GlobalPropertyDependency) -> usize,
    pub Equals: unsafe fn(*const GlobalPropertyDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalPropertyDependency {
    pub base: CompilationDependency,
    pub cell_: PropertyCellRef,
    pub type_: PropertyCellType,
    pub read_only_: bool,
    // Snapshotted value map for kConstantType heap objects; empty otherwise.
    pub value_map_: OptionalMapRef,
}

pub static GlobalPropertyDependency_VTABLE: rt::Const<(rt::VTable<GlobalPropertyDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalPropertyDependency_vtable {
            IsValid: GlobalPropertyDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: GlobalPropertyDependency::Install,
            Hash: GlobalPropertyDependency::Hash,
            Equals: GlobalPropertyDependency::Equals,
        },
    },));

impl GlobalPropertyDependency {
    #[inline]
    pub unsafe fn new(
        cell: PropertyCellRef,
        type_: PropertyCellType,
        read_only: bool,
        value_map: OptionalMapRef,
    ) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kGlobalProperty),
            cell_: cell,
            type_,
            read_only_: read_only,
            value_map_: value_map,
        };
        this.base.vptr = &raw const GlobalPropertyDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let cell = DirectHandle_PropertyCell::new_PropertyCell(PropertyCellRef::object(&raw const (*this).cell_));
        // The dependency is never valid if the cell is 'invalidated'. This is
        // marked by setting the value to the hole.
        if PropertyCell::value(cell.op_arrow().op_arrow().op_arrow()).base.op_eq_1_usize(
            FactoryBase_Factory::property_cell_hole_value(
                Isolate::factory(JSHeapBroker::isolate(broker)) as *mut FactoryBase_Factory
            )
            .op_deref()
            .base
            .base,
        ) {
            return false;
        }
        if (*this).type_ != PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow()).cell_type()
            || (*this).read_only_ != PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow()).IsReadOnly()
        {
            return false;
        }
        // A same-map store can replace the value between the broker's read of the
        // value and its read of the value's map. The replaced object can then
        // transition without changing the cell details, and the recorded map stays
        // stable, so neither existing check catches it.
        if (*this).value_map_.has_value() {
            let value = PropertyCell::value(cell.op_arrow().op_arrow().op_arrow());
            if !IsHeapObject(value)
                || HeapObject::map(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow())
                    .base
                    .base
                    .op_ne_1_usize(
                        MapRef::object(OptionalMapRef_ArrowOperatorHelper::op_arrow(
                            &mut (*this).value_map_.op_arrow(),
                        ))
                        .op_deref()
                        .base
                        .base,
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        rt::temp!(t_2, string);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_0d85(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                            JSHeapBroker::Trace(t_2.p(), broker);
                            t_2.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"Value map change detected in ".as_ptr() as *const [i8; 30]), cell), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47]), c":".as_ptr() as *const [i8; 2]), 869), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_PropertyCell(PropertyCellRef::object(&raw const (*this).cell_)),
            DependentCode::kPropertyCellChangedGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32_bool_usize(
            h.call((*this).cell_.base.base),
            &{ (*this).type_ },
            &raw const (*this).read_only_,
            &if (*this).value_map_.has_value() { h.call((*this).value_map_.op_deref().base.base) } else { 0 },
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsGlobalProperty(that);
        if (*this).value_map_.has_value() != (*zat).value_map_.has_value() {
            return false;
        }
        if (*this).value_map_.has_value()
            && !ObjectRef::equals(
                &raw const (*OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut (*this).value_map_.op_arrow()))
                    .base
                    .base,
                (*zat).value_map_.op_deref().base.base,
            )
        {
            return false;
        }
        ObjectRef::equals(&raw const (*this).cell_.base.base, (*zat).cell_.base.base)
            && (*this).type_ == (*zat).type_
            && (*this).read_only_ == (*zat).read_only_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellDependency_vtable {
    pub IsValid: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ContextCellDependency) -> usize,
    pub Equals: unsafe fn(*const ContextCellDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellDependency {
    pub base: CompilationDependency,
    pub slot_: ContextCellRef,
    pub state_: ContextCell_State,
}

pub static ContextCellDependency_VTABLE: rt::Const<(rt::VTable<ContextCellDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextCellDependency_vtable {
            IsValid: ContextCellDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: ContextCellDependency::Install,
            Hash: ContextCellDependency::Hash,
            Equals: ContextCellDependency::Equals,
        },
    },));

impl ContextCellDependency {
    #[inline]
    pub unsafe fn new(slot: ContextCellRef, state: ContextCell_State) -> Self {
        let mut this = Self { base: CompilationDependency::new(kContextCell), slot_: slot, state_: state };
        this.base.vptr = &raw const ContextCellDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        ContextCellRef::state(&raw const (*this).slot_) == (*this).state_
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_ContextCell(ContextCellRef::object(&raw const (*this).slot_)),
            DependentCode::kContextCellChangedGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_State(h.call((*this).slot_.base.base), &raw const (*this).state_)
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsContextCell(that);
        ObjectRef::equals(&raw const (*this).slot_.base.base, (*zat).slot_.base.base) && (*this).state_ == (*zat).state_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyContextExtensionDependency_vtable {
    pub IsValid: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const EmptyContextExtensionDependency) -> usize,
    pub Equals: unsafe fn(*const EmptyContextExtensionDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyContextExtensionDependency {
    pub base: CompilationDependency,
    pub scope_info_: ScopeInfoRef,
}

pub static EmptyContextExtensionDependency_VTABLE: rt::Const<(rt::VTable<EmptyContextExtensionDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyContextExtensionDependency_vtable {
            IsValid: EmptyContextExtensionDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: EmptyContextExtensionDependency::Install,
            Hash: EmptyContextExtensionDependency::Hash,
            Equals: EmptyContextExtensionDependency::Equals,
        },
    },));

impl EmptyContextExtensionDependency {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kEmptyContextExtension), scope_info_: scope_info };
        this.base.vptr = &raw const EmptyContextExtensionDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !ScopeInfoRef::SomeContextHasExtension(&raw const (*this).scope_info_)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_ScopeInfo(ScopeInfoRef::object(&raw const (*this).scope_info_)),
            DependentCode::kEmptyContextExtensionGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).scope_info_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsEmptyContextExtension(that);
        ObjectRef::equals(&raw const (*this).scope_info_.base.base, (*zat).scope_info_.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectorDependency_vtable {
    pub IsValid: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ProtectorDependency) -> usize,
    pub Equals: unsafe fn(*const ProtectorDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectorDependency {
    pub base: CompilationDependency,
    pub cell_: PropertyCellRef,
}

pub static ProtectorDependency_VTABLE: rt::Const<(rt::VTable<ProtectorDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtectorDependency_vtable {
            IsValid: ProtectorDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: ProtectorDependency::Install,
            Hash: ProtectorDependency::Hash,
            Equals: ProtectorDependency::Equals,
        },
    },));

impl ProtectorDependency {
    #[inline]
    pub unsafe fn new(cell: PropertyCellRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kProtector), cell_: cell };
        this.base.vptr = &raw const ProtectorDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let cell = DirectHandle_PropertyCell::new_PropertyCell(PropertyCellRef::object(&raw const (*this).cell_));
        PropertyCell::value(cell.op_arrow().op_arrow().op_arrow())
            .base
            .op_eq_1_usize(Smi::FromInt(Protectors::kProtectorValid).base)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_PropertyCell(PropertyCellRef::object(&raw const (*this).cell_)),
            DependentCode::kPropertyCellChangedGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).cell_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsProtector(that);
        ObjectRef::equals(&raw const (*this).cell_.base.base, (*zat).cell_.base.base)
    }
}

// Check that an object slot will not change during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSlotValueDependency_vtable {
    pub IsValid: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ObjectSlotValueDependency) -> usize,
    pub Equals: unsafe fn(*const ObjectSlotValueDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSlotValueDependency {
    pub base: CompilationDependency,
    pub object_: Handle_HeapObject,
    pub offset_: i32,
    pub value_: Handle_Object,
}

pub static ObjectSlotValueDependency_VTABLE: rt::Const<(rt::VTable<ObjectSlotValueDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectSlotValueDependency_vtable {
            IsValid: ObjectSlotValueDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: ObjectSlotValueDependency::Install,
            Hash: ObjectSlotValueDependency::Hash,
            Equals: ObjectSlotValueDependency::Equals,
        },
    },));

impl ObjectSlotValueDependency {
    #[inline]
    pub unsafe fn new(object: HeapObjectRef, offset: i32, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kObjectSlotValue),
            object_: HeapObjectRef::object(&raw const object),
            offset_: offset,
            value_: ObjectRef::object(&raw const value),
        };
        this.base.vptr = &raw const ObjectSlotValueDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let current_value: Tagged_Object = if (*this).offset_ as usize == offset_of!(HeapObject, map_) {
            Tagged_Object::new_TaggedImpl_1_usize(HeapObject::map((*this).object_.op_arrow().op_arrow()).base.base)
        } else {
            TaggedField_Object::Relaxed_Load((*this).object_.op_deref(), (*this).offset_)
        };
        (*this).value_.op_deref().base.op_eq_1_usize(current_value.base)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        hash_combine_usize_i32_usize(
            (*this).object_.base.address(),
            &raw const (*this).offset_,
            &(*this).value_.base.address(),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsObjectSlotValue(that);
        HeapObject::address((*this).object_.op_arrow().op_arrow())
            == HeapObject::address((*zat).object_.op_arrow().op_arrow())
            && (*this).offset_ == (*zat).offset_
            && (*this).value_.base.address() == (*zat).value_.base.address()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindDependency_vtable {
    pub IsValid: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const ElementsKindDependency) -> usize,
    pub Equals: unsafe fn(*const ElementsKindDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindDependency {
    pub base: CompilationDependency,
    pub site_: AllocationSiteRef,
    pub kind_: ElementsKind,
}

pub static ElementsKindDependency_VTABLE: rt::Const<(rt::VTable<ElementsKindDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsKindDependency_vtable {
            IsValid: ElementsKindDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: ElementsKindDependency::Install,
            Hash: ElementsKindDependency::Hash,
            Equals: ElementsKindDependency::Equals,
        },
    },));

impl ElementsKindDependency {
    #[inline]
    pub unsafe fn new(site: AllocationSiteRef, kind: ElementsKind) -> Self {
        let mut this = Self { base: CompilationDependency::new(kElementsKind), site_: site, kind_: kind };
        this.base.vptr = &raw const ElementsKindDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let site = DirectHandle_AllocationSite::new_AllocationSite(AllocationSiteRef::object(&raw const (*this).site_));
        let kind: ElementsKind = if AllocationSite::PointsToLiteral(site.op_arrow().op_arrow().op_arrow()) {
            Map::elements_kind(
                HeapObject::map(
                    &raw const (*AllocationSite::boilerplate_AcquireLoadTag(
                        site.op_arrow().op_arrow().op_arrow(),
                        kAcquireLoad,
                    )
                    .op_arrow())
                    .base
                    .base,
                )
                .op_arrow(),
            )
        } else {
            AllocationSite::GetElementsKind(site.op_arrow().op_arrow().op_arrow())
        };
        (*this).kind_ == kind
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle_7125::new_AllocationSite(AllocationSiteRef::object(&raw const (*this).site_)),
            DependentCode::kAllocationSiteTransitionChangedGroup,
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32(h.call((*this).site_.base.base), &((*this).kind_ as i32))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsElementsKind(that);
        ObjectRef::equals(&raw const (*this).site_.base.base, (*zat).site_.base.base) && (*this).kind_ == (*zat).kind_
    }
}

// Only valid if the holder can use direct reads, since validation uses
// GetOwnConstantElementFromHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantElementDependency_vtable {
    pub IsValid: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const OwnConstantElementDependency) -> usize,
    pub Equals: unsafe fn(*const OwnConstantElementDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantElementDependency {
    pub base: CompilationDependency,
    pub holder_: JSObjectRef,
    pub index_: u32,
    pub element_: ObjectRef,
}

pub static OwnConstantElementDependency_VTABLE: rt::Const<(rt::VTable<OwnConstantElementDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OwnConstantElementDependency_vtable {
            IsValid: OwnConstantElementDependency::IsValid,
            PrepareInstall: |p0, p1| unsafe {
                CompilationDependency::PrepareInstall(p0 as *const CompilationDependency, p1)
            },
            Install: OwnConstantElementDependency::Install,
            Hash: OwnConstantElementDependency::Hash,
            Equals: OwnConstantElementDependency::Equals,
        },
    },));

impl OwnConstantElementDependency {
    #[inline]
    pub unsafe fn new(holder: JSObjectRef, index: u32, element: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kOwnConstantElement),
            holder_: holder,
            index_: index,
            element_: element,
        };
        this.base.vptr = &raw const OwnConstantElementDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let holder: Tagged_JSObject = JSObjectRef::object(&raw const (*this).holder_).op_deref();
        let mut maybe_element = JSObjectRef::GetOwnConstantElementFromHeap(
            &raw const (*this).holder_,
            broker,
            JSObject::elements(holder.op_arrow()),
            JSObject::GetElementsKind(holder.op_arrow()),
            (*this).index_,
        );
        if !maybe_element.base.base.base.base.base.has_value() {
            return false;
        }
        let this_1 = &raw const (*optional_Tagged_Object::value(&raw mut maybe_element)).base;
        let a_2 = ObjectRef::object(&raw const (*this).element_).op_deref().base;
        (*this_1).op_eq_1_usize(a_2)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_u32_usize(
            h.call((*this).holder_.base.base.base),
            &raw const (*this).index_,
            &h.call((*this).element_),
        )
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsOwnConstantElement(that);
        ObjectRef::equals(&raw const (*this).holder_.base.base.base, (*zat).holder_.base.base.base)
            && (*this).index_ == (*zat).index_
            && ObjectRef::equals(&raw const (*this).element_, (*zat).element_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSlackTrackingChangeDependency_vtable {
    pub IsValid: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker),
    pub Install: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const NoSlackTrackingChangeDependency) -> usize,
    pub Equals: unsafe fn(*const NoSlackTrackingChangeDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSlackTrackingChangeDependency {
    pub base: CompilationDependency,
    pub map_: MapRef,
}

pub static NoSlackTrackingChangeDependency_VTABLE: rt::Const<(rt::VTable<NoSlackTrackingChangeDependency_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NoSlackTrackingChangeDependency_vtable {
            IsValid: NoSlackTrackingChangeDependency::IsValid,
            PrepareInstall: NoSlackTrackingChangeDependency::PrepareInstall,
            Install: NoSlackTrackingChangeDependency::Install,
            Hash: NoSlackTrackingChangeDependency::Hash,
            Equals: NoSlackTrackingChangeDependency::Equals,
        },
    },));

impl NoSlackTrackingChangeDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(kNoSlackTrackingChange), map_: map };
        this.base.vptr = &raw const NoSlackTrackingChangeDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if MapRef::construction_counter(&raw const (*this).map_) != 0
            && Map::construction_counter(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow()) == 0
        {
            // Slack tracking finished during compilation.
            return false;
        }
        MapRef::UnusedPropertyFields(&raw const (*this).map_)
            == Map::UnusedPropertyFields(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow())
            && MapRef::GetInObjectProperties(&raw const (*this).map_)
                == Map::GetInObjectProperties(MapRef::object(&raw const (*this).map_).op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, p1: *mut JSHeapBroker) {}

    #[inline]
    pub unsafe fn Install(this: *const Self, p1: *mut JSHeapBroker, p2: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize(h.call((*this).map_.base.base))
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsNoSlackTrackingChange(that);
        ObjectRef::equals(&raw const (*this).map_.base.base, (*zat).map_.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapInstanceSizePredictionDependency_vtable {
    pub IsValid: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker) -> bool,
    pub PrepareInstall: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker),
    pub Install:
        unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub Hash: unsafe fn(*const InitialMapInstanceSizePredictionDependency) -> usize,
    pub Equals: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *const CompilationDependency) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapInstanceSizePredictionDependency {
    pub base: CompilationDependency,
    pub function_: JSFunctionRef,
    pub instance_size_: i32,
}

pub static InitialMapInstanceSizePredictionDependency_VTABLE: rt::Const<(
    rt::VTable<InitialMapInstanceSizePredictionDependency_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InitialMapInstanceSizePredictionDependency_vtable {
        IsValid: InitialMapInstanceSizePredictionDependency::IsValid,
        PrepareInstall: InitialMapInstanceSizePredictionDependency::PrepareInstall,
        Install: InitialMapInstanceSizePredictionDependency::Install,
        Hash: InitialMapInstanceSizePredictionDependency::Hash,
        Equals: InitialMapInstanceSizePredictionDependency::Equals,
    },
},));

impl InitialMapInstanceSizePredictionDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef, instance_size: i32) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(kInitialMapInstanceSizePrediction),
            function_: function,
            instance_size_: instance_size,
        };
        this.base.vptr = &raw const InitialMapInstanceSizePredictionDependency_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        // The dependency is valid if the prediction is the same as the current
        // slack tracking result.
        if !JSFunction::has_initial_map(JSFunctionRef::object(&raw const (*this).function_).op_arrow().op_arrow()) {
            return false;
        }
        let instance_size = JSFunction::ComputeInstanceSizeWithMinSlack(
            JSFunctionRef::object(&raw const (*this).function_).op_arrow().op_arrow(),
            JSHeapBroker::isolate(broker),
        );
        instance_size == (*this).instance_size_
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, broker: *mut JSHeapBroker) {
        JSFunction::CompleteInobjectSlackTrackingIfActive(
            JSFunctionRef::object(&raw const (*this).function_).op_arrow().op_arrow(),
            JSHeapBroker::isolate(broker),
        );
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRef_Hash);
        hash_combine_usize_i32(h.call((*this).function_.base.base.base.base), &raw const (*this).instance_size_)
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::AsInitialMapInstanceSizePrediction(that);
        ObjectRef::equals(&raw const (*this).function_.base.base.base.base, (*zat).function_.base.base.base.base)
            && (*this).instance_size_ == (*zat).instance_size_
    }
}

impl CompilationDependencies {
    pub unsafe fn RecordDependency(this: *mut Self, dependency: *const CompilationDependency) {
        if !dependency.is_null() {
            unordered_set_d5ea::insert(&raw mut (*this).dependencies_.base, &raw const dependency);
        }
    }

    pub unsafe fn DependOnInitialMap(this: *mut Self, mut function: JSFunctionRef) -> MapRef {
        let mut map = JSFunctionRef::initial_map(&raw const function, (*this).broker_);
        Self::RecordDependency(
            this,
            Zone::New_b7db((*this).zone_, &raw const (*this).broker_, &raw mut function, &raw mut map)
                as *const CompilationDependency,
        );
        map
    }

    pub unsafe fn DependOnPrototypeProperty(this: *mut Self, mut function: JSFunctionRef) -> HeapObjectRef {
        let mut prototype = JSFunctionRef::instance_prototype(&raw const function, (*this).broker_);
        Self::RecordDependency(
            this,
            Zone::New_63a0((*this).zone_, &raw const (*this).broker_, &raw mut function, &raw mut prototype)
                as *const CompilationDependency,
        );
        prototype
    }

    pub unsafe fn DependOnStableMap(this: *mut Self, mut map: MapRef) {
        if MapRef::CanTransition(&raw const map) {
            Self::RecordDependency(
                this,
                Zone::New_StableMapDependency_MapRef_ref((*this).zone_, &raw mut map) as *const CompilationDependency,
            );
        }
    }

    pub unsafe fn DependOnConstantInDictionaryPrototypeChain(
        this: *mut Self,
        mut receiver_map: MapRef,
        mut property_name: NameRef,
        mut constant: ObjectRef,
        mut kind: PropertyKind,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_3101(
                (*this).zone_,
                &raw mut receiver_map,
                &raw mut property_name,
                &raw mut constant,
                &raw mut kind,
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnFieldConstness(
        this: *mut Self,
        mut map: MapRef,
        mut owner: MapRef,
        mut descriptor: InternalIndex,
    ) -> PropertyConstness {
        let constness: PropertyConstness =
            MapRef::GetPropertyDetails(&raw const map, (*this).broker_, descriptor).constness();
        if constness == property_constness::kMutable {
            return constness;
        }
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::CanHaveFastTransitionableElementsKind_InstanceType(MapRef::instance_type(&raw const map)) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !MapRef::is_stable(&raw const map) {
                return property_constness::kMutable;
            }
            Self::DependOnStableMap(this, map);
        }
        Self::RecordDependency(
            this,
            Zone::New_63c1((*this).zone_, &raw mut map, &raw mut owner, &raw mut descriptor)
                as *const CompilationDependency,
        );
        property_constness::kConst
    }

    pub unsafe fn FieldConstnessDependencyOffTheRecord(
        this: *mut Self,
        mut map: MapRef,
        mut owner: MapRef,
        mut descriptor: InternalIndex,
    ) -> optional_const_CompilationDependency_ptr {
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::CanHaveFastTransitionableElementsKind_InstanceType(MapRef::instance_type(&raw const map)) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !MapRef::is_stable(&raw const map) {
                return optional_const_CompilationDependency_ptr::new();
            }
            Self::DependOnStableMap(this, map);
        }
        optional_const_CompilationDependency_ptr::new_FieldConstnessDependency_ptr_0(Zone::New_63c1(
            (*this).zone_,
            &raw mut map,
            &raw mut owner,
            &raw mut descriptor,
        ))
    }

    pub unsafe fn DependOnGlobalProperty(this: *mut Self, mut cell: PropertyCellRef) {
        let mut type_: PropertyCellType = PropertyCellRef::property_details(&raw const cell).cell_type();
        let mut read_only: bool = PropertyCellRef::property_details(&raw const cell).IsReadOnly();
        // Read the map through the broker so validation checks the same map the
        // compiler used.
        let mut value_map = OptionalMapRef::new();
        if type_ == property_cell_type::kConstantType {
            let value = PropertyCellRef::value(&raw const cell, (*this).broker_);
            if ObjectRef::IsHeapObject(&raw const value) {
                value_map = OptionalMapRef::new_MapRef(HeapObjectRef::map(
                    &ObjectRef::AsHeapObject(&raw const value),
                    (*this).broker_,
                ));
            }
        }
        Self::RecordDependency(
            this,
            Zone::New_85a0((*this).zone_, &raw mut cell, &raw mut type_, &raw mut read_only, &raw mut value_map)
                as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnContextCell_ContextRef(
        this: *mut Self,
        script_context: ContextRef,
        index: usize,
        mut state: ContextCell_State,
        broker: *mut JSHeapBroker,
    ) -> bool {
        if !Context::HasContextCells(ContextRef::object(&raw const script_context).op_arrow().op_arrow()) {
            return false;
        }
        let value = ContextRef::get(&raw const script_context, broker, index as i32);
        if !value.to_bool()
            || !ObjectRef::IsContextCell(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut value.op_arrow()))
        {
            return false;
        }
        let mut slot = ObjectRef::AsContextCell(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut value.op_arrow()));
        Self::RecordDependency(
            this,
            Zone::New_b63c((*this).zone_, &raw mut slot, &raw mut state) as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn DependOnContextCell(this: *mut Self, mut slot: ContextCellRef, mut state: ContextCell_State) -> bool {
        Self::RecordDependency(
            this,
            Zone::New_b63c((*this).zone_, &raw mut slot, &raw mut state) as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn DependOnEmptyContextExtension(this: *mut Self, mut scope_info: ScopeInfoRef) -> bool {
        if !(*v8_flags.p()).empty_context_extension_dep.to_bool() {
            return false;
        }
        if HeapLayout::InReadOnlySpace(ScopeInfoRef::object(&raw const scope_info).op_deref().base)
            || ScopeInfo::SomeContextHasExtension(ScopeInfoRef::object(&raw const scope_info).op_arrow().op_arrow())
        {
            // There are respective contexts with non-empty context extension, so
            // dynamic checks are required.
            return false;
        }
        Self::RecordDependency(
            this,
            Zone::New_4255((*this).zone_, &raw mut scope_info) as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn DependOnProtector(this: *mut Self, mut cell: PropertyCellRef) -> bool {
        PropertyCellRef::CacheAsProtector(&raw const cell, (*this).broker_);
        if ObjectRef::AsSmi(&PropertyCellRef::value(&raw const cell, (*this).broker_)) != Protectors::kProtectorValid {
            return false;
        }
        Self::RecordDependency(this, Zone::New_af28((*this).zone_, &raw mut cell) as *const CompilationDependency);
        true
    }

    pub unsafe fn DependOnMegaDOMProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::mega_dom_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnNoProfilingProtector(this: *mut Self) -> bool {
        if Isolate::is_profiling(JSHeapBroker::isolate((*this).broker_)) {
            return false;
        }
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::no_profiling_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnNoUndetectableObjectsProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::no_undetectable_objects_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnArrayBufferDetachingProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::array_buffer_detaching_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnArrayBufferMutableProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::array_buffer_mutable_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnArrayIteratorProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::array_iterator_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnArraySpeciesProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::array_species_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnNoElementsProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::no_elements_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnNoDateTimeConfigurationChangeProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::no_date_time_configuration_change_protector(Isolate::factory(JSHeapBroker::isolate(
                    (*this).broker_,
                ))),
            ),
        )
    }

    pub unsafe fn DependOnPromiseHookProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::promise_hook_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnPromiseSpeciesProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::promise_species_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnPromiseThenProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::promise_then_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker_))),
            ),
        )
    }

    pub unsafe fn DependOnStringWrapperToPrimitiveProtector(this: *mut Self) -> bool {
        Self::DependOnProtector(
            this,
            MakeRef_PropertyCell(
                (*this).broker_,
                Factory::string_wrapper_to_primitive_protector(Isolate::factory(JSHeapBroker::isolate(
                    (*this).broker_,
                ))),
            ),
        )
    }

    pub unsafe fn DependOnElementsKind(this: *mut Self, mut site: AllocationSiteRef) {
        let mut kind: ElementsKind = if AllocationSiteRef::PointsToLiteral(&raw const site) {
            MapRef::elements_kind(&HeapObjectRef::map(
                &AllocationSiteRef::boilerplate(&raw const site, (*this).broker_).value().base.base,
                (*this).broker_,
            ))
        } else {
            AllocationSiteRef::GetElementsKind(&raw const site)
        };
        if AllocationSite::ShouldTrack(kind) {
            Self::RecordDependency(
                this,
                Zone::New_8c04((*this).zone_, &raw mut site, &raw mut kind) as *const CompilationDependency,
            );
        }
    }

    pub unsafe fn DependOnObjectSlotValue(
        this: *mut Self,
        mut object: HeapObjectRef,
        mut offset: i32,
        mut value: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_fc32((*this).zone_, &raw mut object, &raw mut offset, &raw mut value)
                as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantElement(
        this: *mut Self,
        mut holder: JSObjectRef,
        mut index: u32,
        mut element: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_995b((*this).zone_, &raw mut holder, &raw mut index, &raw mut element)
                as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantDataProperty(
        this: *mut Self,
        mut holder: JSObjectRef,
        mut map: MapRef,
        mut index: FieldIndex,
        mut value: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_9948(
                (*this).zone_,
                &raw const (*this).broker_,
                &raw mut holder,
                &raw mut map,
                &raw mut index,
                &raw mut value,
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantDoubleProperty(
        this: *mut Self,
        mut holder: JSObjectRef,
        mut map: MapRef,
        mut index: FieldIndex,
        mut value: Float64,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_fc66(
                (*this).zone_,
                &raw const (*this).broker_,
                &raw mut holder,
                &raw mut map,
                &raw mut index,
                &raw mut value,
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantDictionaryProperty(
        this: *mut Self,
        mut holder: JSObjectRef,
        mut index: InternalIndex,
        mut value: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_00c5((*this).zone_, &raw const (*this).broker_, &raw mut holder, &raw mut index, &raw mut value)
                as *const CompilationDependency,
        );
    }
}

#[inline(always)]
pub unsafe fn TraceInvalidCompilationDependency(broker: *mut JSHeapBroker, d: *const CompilationDependency) {
    PrintF(
        c"Compilation aborted due to invalid dependency: %s\n".as_ptr(),
        rt::va!(CompilationDependency::ToString(d)),
    );
}

impl CompilationDependencies {
    pub unsafe fn Commit(this: *mut Self, code: Handle_Code) -> bool {
        if !Self::PrepareInstall(this) {
            return false;
        }
        {
            let mut pending_deps = rt::room!(PendingDependencies);
            PendingDependencies::ctor(&raw mut pending_deps, (*this).zone_);
            let mut begin_1 = unordered_set_d5ea::begin(&raw mut (*this).dependencies_.base);
            let end_1 = unordered_set_d5ea::end(&raw mut (*this).dependencies_.base);
            while op_ne___hash_const_iterator_fc21_ref(begin_1, end_1) {
                let dep = *begin_1.op_deref();
                // Check each dependency's validity again right before installing it,
                // because the first iteration above might have invalidated some
                // dependencies. For example, PrototypePropertyDependency::PrepareInstall
                // can call EnsureHasInitialMap, which can invalidate a
                // StableMapDependency on the prototype object's map.
                if !((**(dep as *const *const CompilationDependency_vtable)).IsValid)(dep, (*this).broker_) {
                    if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
                        TraceInvalidCompilationDependency((*this).broker_, dep);
                    }
                    unordered_set_d5ea::clear(&raw mut (*this).dependencies_.base);
                    return false;
                }
                ((**(dep as *const *const CompilationDependency_vtable)).Install)(
                    dep,
                    (*this).broker_,
                    &raw mut pending_deps,
                );
                __hash_const_iterator_fc21::op_inc(&raw mut begin_1);
            }
            PendingDependencies::InstallAll(&raw mut pending_deps, JSHeapBroker::isolate((*this).broker_), code);
        }
        // It is even possible that a GC during the above installations invalidated
        // one of the dependencies. However, this should only affect function
        // consistency dependencies, which we assert below. It is safe to return
        // successfully in this case, because since the function state was deemed
        // consistent above, that means the compilation saw a self-consistent state
        // of the jsfunction.
        if (*v8_flags.p()).stress_gc_during_compilation.to_bool() {
            Heap::PreciseCollectAllGarbage(
                Isolate::heap(JSHeapBroker::isolate((*this).broker_)),
                GCFlags::new_GCFlag(gc_flag::kForced),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
            );
        }
        unordered_set_d5ea::clear(&raw mut (*this).dependencies_.base);
        true
    }

    pub unsafe fn PrepareInstall(this: *mut Self) -> bool {
        if (*v8_flags.p()).predictable.to_bool() {
            return Self::PrepareInstallPredictable(this);
        }
        let mut begin_1 = unordered_set_d5ea::begin(&raw mut (*this).dependencies_.base);
        let end_1 = unordered_set_d5ea::end(&raw mut (*this).dependencies_.base);
        while op_ne___hash_const_iterator_fc21_ref(begin_1, end_1) {
            let dep = *begin_1.op_deref();
            if !((**(dep as *const *const CompilationDependency_vtable)).IsValid)(dep, (*this).broker_) {
                if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
                    TraceInvalidCompilationDependency((*this).broker_, dep);
                }
                unordered_set_d5ea::clear(&raw mut (*this).dependencies_.base);
                return false;
            }
            ((**(dep as *const *const CompilationDependency_vtable)).PrepareInstall)(dep, (*this).broker_);
            __hash_const_iterator_fc21::op_inc(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn PrepareInstallPredictable(this: *mut Self) -> bool {
        rt::check!((*v8_flags.p()).predictable.to_bool(), V8_Fatal, c"v8_flags.predictable");
        let mut deps = rt::room!(vector_const_CompilationDependency_ptr);
        vector_const_CompilationDependency_ptr::ctor_9029(
            &raw mut deps,
            unordered_set_d5ea::begin(&raw mut (*this).dependencies_.base),
            unordered_set_d5ea::end(&raw mut (*this).dependencies_.base),
        );
        let _deps = rt::guard(&raw mut deps);
        sort_ff75(
            vector_const_CompilationDependency_ptr::begin(&raw mut deps),
            vector_const_CompilationDependency_ptr::end(&raw mut deps),
        );
        for dep in rt::values(
            vector_const_CompilationDependency_ptr::begin(&raw mut deps).__i_,
            vector_const_CompilationDependency_ptr::end(&raw mut deps).__i_,
        ) {
            if !((**(dep as *const *const CompilationDependency_vtable)).IsValid)(dep, (*this).broker_) {
                if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
                    TraceInvalidCompilationDependency((*this).broker_, dep);
                }
                unordered_set_d5ea::clear(&raw mut (*this).dependencies_.base);
                return false;
            }
            ((**(dep as *const *const CompilationDependency_vtable)).PrepareInstall)(dep, (*this).broker_);
        }
        true
    }
}

impl CompilationDependency {
    pub unsafe fn AsConsistentJSFunctionView(this: *const Self) -> *const ConsistentJSFunctionViewDependency {
        this as *const ConsistentJSFunctionViewDependency
    }

    pub unsafe fn AsConstantInDictionaryPrototypeChain(
        this: *const Self,
    ) -> *const ConstantInDictionaryPrototypeChainDependency {
        this as *const ConstantInDictionaryPrototypeChainDependency
    }

    pub unsafe fn AsContextCell(this: *const Self) -> *const ContextCellDependency {
        this as *const ContextCellDependency
    }

    pub unsafe fn AsElementsKind(this: *const Self) -> *const ElementsKindDependency {
        this as *const ElementsKindDependency
    }

    pub unsafe fn AsEmptyContextExtension(this: *const Self) -> *const EmptyContextExtensionDependency {
        this as *const EmptyContextExtensionDependency
    }

    pub unsafe fn AsFieldConstness(this: *const Self) -> *const FieldConstnessDependency {
        this as *const FieldConstnessDependency
    }

    pub unsafe fn AsFieldRepresentation(this: *const Self) -> *const FieldRepresentationDependency {
        this as *const FieldRepresentationDependency
    }

    pub unsafe fn AsFieldType(this: *const Self) -> *const FieldTypeDependency { this as *const FieldTypeDependency }

    pub unsafe fn AsGlobalProperty(this: *const Self) -> *const GlobalPropertyDependency {
        this as *const GlobalPropertyDependency
    }

    pub unsafe fn AsInitialMap(this: *const Self) -> *const InitialMapDependency { this as *const InitialMapDependency }

    pub unsafe fn AsInitialMapInstanceSizePrediction(
        this: *const Self,
    ) -> *const InitialMapInstanceSizePredictionDependency {
        this as *const InitialMapInstanceSizePredictionDependency
    }

    pub unsafe fn AsNoSlackTrackingChange(this: *const Self) -> *const NoSlackTrackingChangeDependency {
        this as *const NoSlackTrackingChangeDependency
    }

    pub unsafe fn AsObjectSlotValue(this: *const Self) -> *const ObjectSlotValueDependency {
        this as *const ObjectSlotValueDependency
    }

    pub unsafe fn AsOwnConstantDataProperty(this: *const Self) -> *const OwnConstantDataPropertyDependency {
        this as *const OwnConstantDataPropertyDependency
    }

    pub unsafe fn AsOwnConstantDictionaryProperty(this: *const Self) -> *const OwnConstantDictionaryPropertyDependency {
        this as *const OwnConstantDictionaryPropertyDependency
    }

    pub unsafe fn AsOwnConstantDoubleProperty(this: *const Self) -> *const OwnConstantDoublePropertyDependency {
        this as *const OwnConstantDoublePropertyDependency
    }

    pub unsafe fn AsOwnConstantElement(this: *const Self) -> *const OwnConstantElementDependency {
        this as *const OwnConstantElementDependency
    }

    pub unsafe fn AsProtector(this: *const Self) -> *const ProtectorDependency { this as *const ProtectorDependency }

    pub unsafe fn AsPrototypeProperty(this: *const Self) -> *const PrototypePropertyDependency {
        this as *const PrototypePropertyDependency
    }

    pub unsafe fn AsStableMap(this: *const Self) -> *const StableMapDependency { this as *const StableMapDependency }

    pub unsafe fn AsTransition(this: *const Self) -> *const TransitionDependency { this as *const TransitionDependency }
}

impl CompilationDependencies {
    pub unsafe fn DependOnStablePrototypeChains(
        this: *mut Self,
        receiver_maps: *const ZoneVector_MapRef,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        for receiver_map in
            rt::values(ZoneVector_MapRef::begin_const(receiver_maps), ZoneVector_MapRef::end_const(receiver_maps))
        {
            Self::DependOnStablePrototypeChain(this, receiver_map, start, last_prototype);
        }
    }

    pub unsafe fn DependOnStablePrototypeChain(
        this: *mut Self,
        mut receiver_map: MapRef,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        if MapRef::IsPrimitiveMap(&raw const receiver_map) {
            // Perform the implicit ToObject for primitives here.
            // Implemented according to ES6 section 7.3.2 GetV (V, P).
            // Note: Keep sync'd with AccessInfoFactory::ComputePropertyAccessInfo.
            let constructor = NativeContextRef::GetConstructorFunction(
                &JSHeapBroker::target_native_context((*this).broker_),
                (*this).broker_,
                receiver_map,
            );
            receiver_map = JSFunctionRef::initial_map(&constructor.value(), (*this).broker_);
        }
        if start as i32 == kStartAtReceiver as i32 {
            Self::DependOnStableMap(this, receiver_map);
        }
        let mut map = receiver_map;
        loop {
            let proto = MapRef::prototype(&raw const map, (*this).broker_);
            if !ObjectRef::IsJSObject(&raw const proto.base) {
                let _cmp = CmpEQImpl_OddballType_OddballType(
                    MapRef::oddball_type(&HeapObjectRef::map(&raw const proto, (*this).broker_), (*this).broker_),
                    oddball_type::kNull,
                );
                rt::check!(_cmp, V8_Fatal, c"proto.map(broker_).oddball_type(broker_) == OddballType::kNull");
                break;
            }
            map = HeapObjectRef::map(&raw const proto, (*this).broker_);
            Self::DependOnStableMap(this, map);
            if last_prototype.has_value()
                && ObjectRef::equals(&raw const proto.base, last_prototype.op_deref().base.base.base)
            {
                break;
            }
        }
    }

    pub unsafe fn DependOnElementsKinds(this: *mut Self, site: AllocationSiteRef) {
        let mut current = site;
        loop {
            Self::DependOnElementsKind(this, current);
            if !ObjectRef::IsAllocationSite(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_)) {
                break;
            }
            current = ObjectRef::AsAllocationSite(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_));
        }
        let _cmp = CmpEQImpl_i32_i32(
            ObjectRef::AsSmi(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_)),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"current.nested_site(broker_).AsSmi() == 0");
    }

    pub unsafe fn DependOnConsistentJSFunctionView(this: *mut Self, mut function: JSFunctionRef) {
        Self::RecordDependency(this, Zone::New_c863((*this).zone_, &raw mut function) as *const CompilationDependency);
    }

    pub unsafe fn DependOnNoSlackTrackingChange(this: *mut Self, mut map: MapRef) {
        if MapRef::construction_counter(&raw const map) == 0 {
            return;
        }
        Self::RecordDependency(this, Zone::New_2ee9((*this).zone_, &raw mut map) as *const CompilationDependency);
    }
}

impl SlackTrackingPrediction {
    pub unsafe fn ctor(this: *mut Self, initial_map: MapRef, instance_size: i32) {
        (*this).instance_size_ = instance_size;
        (*this).inobject_property_count_ = instance_size
            .wrapping_shr(kTaggedSizeLog2 as u32)
            .wrapping_sub(MapRef::GetInObjectPropertiesStartInWords(&raw const initial_map) as i32);
    }
}

impl CompilationDependencies {
    pub unsafe fn DependOnInitialMapInstanceSizePrediction(
        this: *mut Self,
        mut function: JSFunctionRef,
    ) -> SlackTrackingPrediction {
        let initial_map = Self::DependOnInitialMap(this, function);
        let mut instance_size = JSFunctionRef::InitialMapInstanceSizeWithMinSlack(&raw const function, (*this).broker_);
        // Currently, we always install the prediction dependency. If this turns out
        // to be too expensive, we can only install the dependency if slack
        // tracking is active.
        Self::RecordDependency(
            this,
            Zone::New_098f((*this).zone_, &raw mut function, &raw mut instance_size) as *const CompilationDependency,
        );
        let _cmp = CmpLEImpl_i32_i32(
            instance_size,
            MapRef::instance_size(&JSFunctionRef::initial_map(&raw const function, (*this).broker_)),
        );
        rt::check!(_cmp, V8_Fatal, c"instance_size <= function.initial_map(broker_).instance_size()");
        {
            let mut v_1 = rt::room!(SlackTrackingPrediction);
            SlackTrackingPrediction::ctor(&raw mut v_1, initial_map, instance_size);
            v_1
        }
    }

    pub unsafe fn TransitionDependencyOffTheRecord(
        this: *const Self,
        mut target_map: MapRef,
    ) -> *const CompilationDependency {
        if MapRef::CanBeDeprecated(&raw const target_map) {
            Zone::New_TransitionDependency_MapRef_ref((*this).zone_, &raw mut target_map)
                as *const CompilationDependency
        } else {
            std::ptr::null::<CompilationDependency>()
        }
    }

    pub unsafe fn FieldRepresentationDependencyOffTheRecord(
        this: *const Self,
        mut map: MapRef,
        mut owner: MapRef,
        mut descriptor: InternalIndex,
        mut representation: Representation,
    ) -> *const CompilationDependency {
        Zone::New_7355((*this).zone_, &raw mut map, &raw mut owner, &raw mut descriptor, &raw mut representation)
            as *const CompilationDependency
    }

    pub unsafe fn FieldTypeDependencyOffTheRecord(
        this: *const Self,
        mut map: MapRef,
        mut owner: MapRef,
        mut descriptor: InternalIndex,
        mut type_: ObjectRef,
    ) -> *const CompilationDependency {
        Zone::New_7ea1((*this).zone_, &raw mut map, &raw mut owner, &raw mut descriptor, &raw mut type_)
            as *const CompilationDependency
    }

    pub unsafe fn DependOnFieldRepresentation(
        this: *mut Self,
        mut map: MapRef,
        mut owner: MapRef,
        mut descriptor: InternalIndex,
        mut representation: Representation,
    ) {
        Self::RecordDependency(
            this,
            Zone::New_7355((*this).zone_, &raw mut map, &raw mut owner, &raw mut descriptor, &raw mut representation)
                as *const CompilationDependency,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlackTrackingPrediction {
    pub instance_size_: i32,
    pub inobject_property_count_: i32,
}

impl SlackTrackingPrediction {
    #[inline]
    pub unsafe fn inobject_property_count(self) -> i32 { self.inobject_property_count_ }

    #[inline]
    pub unsafe fn instance_size(self) -> i32 { self.instance_size_ }
}

// Collects and installs dependencies of the code that is being generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencies {
    pub zone_: *mut Zone,
    pub broker_: *mut JSHeapBroker,
    pub dependencies_: ZoneUnorderedSet_12a3,
}

impl CompilationDependencies {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedSet_12a3::dtor(&raw mut (*this).dependencies_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencies_CompilationDependencyHash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencies_CompilationDependencyEqual {
    pub _empty: u8,
}
