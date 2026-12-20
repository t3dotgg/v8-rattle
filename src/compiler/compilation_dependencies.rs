// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compilation-dependencies.cc, src/compiler/compilation-dependencies.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{sort_e71b, sort_ff75};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_fc21};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_ref_T_570_3bde1, __Cr_op_shl_StdoutStream_ref_T_570_f4cff, endl_i8_char_traits_i8,
    op_shl_StdoutStream_i32_0, op_shl_StdoutStream_string_0, op_shl_i8_array_ref,
};
use crate::lib::__vector::vector::{vector_1de1, vector_const_CompilationDependency_ptr};
use crate::lib::string::basic_string;
use crate::lib::unordered_set::unordered_set_d5ea;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{hash_combine, hash_value_usize};
use crate::src::base::hashmap::TemplateHashMapImpl_c966;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_6562b,
    base_CmpEQImpl_T_T_424_b1995,
};
use crate::src::common::globals::{
    WhereToStart, garbage_collection_reason, kAcquireLoad, kStartAtReceiver, kTaggedSizeLog2,
};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ContextCellRef, ContextRef, HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NameRef,
    NativeContextRef, ObjectRef, ObjectRef_Hash, OptionalRef, OptionalRef_ArrowOperatorHelper, PropertyCellRef,
    ScopeInfoRef, oddball_type, ref_serialization_kind, ref_traits_JSObject,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_PropertyCell};
use crate::src::copies::base::hashing::{
    hash_combine_CompilationDependencyKind_usize, hash_combine_usize, hash_combine_usize_State, hash_combine_usize_i32,
    hash_combine_usize_i32_Kind, hash_combine_usize_i32_bool_usize, hash_combine_usize_i32_usize,
    hash_combine_usize_u32_usize, hash_combine_usize_usize_usize_i32, hash_combine_usize_usize_usize_usize,
};
use crate::src::copies::base::logging::CmpEQImpl_478f;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, ContextCell_State};
use crate::src::objects::dependent_code::{DependentCode, DependentCode_DependencyGroup};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsAccessorPair, IsHeapNumber, IsJSObject_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::{ACCESSOR_GETTER, Object};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyCellType, PropertyConstness, PropertyKind, Representation, property_cell_type, property_constness,
    property_kind,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::Union_Map_PropertyCell_1f90;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneUnorderedSet_12a3, ZoneVector};
use rt::offset_of;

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
        (*lhs).kind == (*rhs).kind && ((**(lhs as *const *const CompilationDependency_vtable)).Equals)(lhs, rhs)
    }
}

/// Dependencies can only be fully deduplicated immediately prior to
/// installation (because PrepareInstall may create the object on which the dep
/// will be installed). We gather and dedupe deps in this class, and install
/// them from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies {
    pub deps_: TemplateHashMapImpl_c966,
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        TemplateHashMapImpl_c966::ctor_u32_T_ZoneAllocationPolicy(
            &raw mut (*this).deps_,
            8,
            PendingDependencies_HandleValueEqual { _empty: 0 },
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
    }

    #[inline]
    pub unsafe fn Register(
        this: *mut Self,
        object: Handle<Union_Map_PropertyCell_1f90>,
        group: DependentCode_DependencyGroup,
    ) {
        // InstructionStream, which are per-local Isolate, cannot depend on objects
        // in the shared or RO heaps. Shared and RO heap dependencies are designed
        // to never invalidate assumptions. E.g., maps for shared structs do not
        // have transitions or change the shape of their fields. See
        // DependentCode::DeoptimizeDependencyGroups for corresponding DCHECK.
        if HeapLayout::InWritableSharedSpace(object.internal_op_deref_const_693fd().base)
            || HeapLayout::InReadOnlySpace(object.internal_op_deref_const_693fd().base)
        {
            return;
        }
        <Flags<u32>>::base_op_or_assign_T_1775b(
            &raw mut (*TemplateHashMapImpl_c966::LookupOrInsert_Handle_7125_ref(
                &raw mut (*this).deps_,
                &raw const object,
                Self::HandleValueHash(
                    this,
                    DirectHandle::<Union_Map_PropertyCell_1f90>::internal_new_T_674_f08ef(object),
                ),
            ))
            .value,
            group,
        );
    }

    #[inline]
    pub unsafe fn InstallAll(this: *mut Self, isolate: *mut Isolate, code: Handle<Code>) {
        if (*v8_flags.p()).predictable.to_bool() {
            Self::InstallAllPredictable(this, isolate, code);
            return;
        }
        // With deduplication done we no longer rely on the object address for
        // hashing.
        let mut entry = TemplateHashMapImpl_c966::base_Start_const_ad212(&raw const (*this).deps_);
        while !entry.is_null() {
            DependentCode::InstallDependency(isolate, code, (*entry).key, (*entry).value);
            entry = TemplateHashMapImpl_c966::Next(&raw const (*this).deps_, entry);
        }
        TemplateHashMapImpl_c966::Invalidate(&raw mut (*this).deps_);
    }

    #[inline]
    pub unsafe fn InstallAllPredictable(this: *mut Self, isolate: *mut Isolate, code: Handle<Code>) {
        rt::check!((*v8_flags.p()).predictable.to_bool(), V8_Fatal, c"v8_flags.predictable");
        // First, guarantee predictable iteration order.
        let mut entries = vector_1de1::new();
        let _entries = rt::guard(&raw mut entries);
        vector_1de1::__Cr_reserve_usize_4df19(
            &raw mut entries,
            TemplateHashMapImpl_c966::base_occupancy_const_bf17b(&raw const (*this).deps_) as usize,
        );
        let mut entry = TemplateHashMapImpl_c966::base_Start_const_ad212(&raw const (*this).deps_);
        while !entry.is_null() {
            vector_1de1::__Cr_push_back_T_7444b(&raw mut entries, entry);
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
        HeapObject::ptr((*lhs).key.internal_op_arrow_const_98e75().base.op_arrow())
            < HeapObject::ptr((*rhs).key.internal_op_arrow_const_98e75().base.op_arrow())
    }
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn HandleValueHash(this: *mut Self, handle: DirectHandle<Union_Map_PropertyCell_1f90>) -> u32 {
        hash_value_usize(HeapObject::ptr(handle.op_arrow().internal_op_arrow_const_98e75().base.op_arrow())) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies_HandleValueEqual {
    pub _empty: u8,
}

impl PendingDependencies_HandleValueEqual {
    #[inline]
    pub unsafe fn call(
        self,
        hash1: u32,
        hash2: u32,
        lhs: DirectHandle<Union_Map_PropertyCell_1f90>,
        rhs: Handle<Union_Map_PropertyCell_1f90>,
    ) -> bool {
        hash1 == hash2 && lhs.is_identical_to::<Union_Map_PropertyCell_1f90>(rhs)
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
        let function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(JSFunctionRef::object(&raw const (*this).function_));
        JSFunction::has_initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_eq::<1>(MapRef::object(&raw const (*this).initial_map_).internal_op_deref_const_a21ff().base.base)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(MapRef::object(&raw const (*this).initial_map_)),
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
        let function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(JSFunctionRef::object(&raw const (*this).function_));
        JSFunction::has_prototype_slot(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && JSFunction::has_instance_prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && !JSFunction::PrototypeRequiresRuntimeLookup(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            && JSFunction::instance_prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_eq::<1>(ObjectRef::object(&raw const (*this).prototype_).internal_op_deref_const_2e33d().base)
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, broker: *mut JSHeapBroker) {
        let function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(JSFunctionRef::object(&raw const (*this).function_));
        if !JSFunction::has_initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            JSFunction::EnsureHasInitialMap(JSHeapBroker::isolate(broker), function);
        }
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(JSFunctionRef::object(&raw const (*this).function_));
        rt::check!(
            JSFunction::has_initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"function->has_initial_map()"
        );
        let initial_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSHeapBroker::isolate(broker),
        );
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(initial_map),
            DependentCode::kInitialMapChangedGroup,
        );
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
        !Map::is_dictionary_map(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow())
            && Map::is_stable(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(MapRef::object(&raw const (*this).map_)),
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

    /// Checks that |constant_| is still the value of accessing |property_name_|
    /// starting at |receiver_map_|.
    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Self::GetHolderIfValid(this, broker).base.is_null()
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let isolate = JSHeapBroker::isolate(broker);
        let holder =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::GetHolderIfValid(this, broker).ToHandleChecked());
        let mut map = MapRef::object(&raw const (*this).receiver_map_);
        while Map::prototype(map.internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(holder.internal_op_deref_const_6bcd5().base.base)
        {
            map = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(Map::prototype(map.internal_op_arrow_const_e867b().op_arrow()).base.op_arrow()),
                isolate,
            );
            PendingDependencies::Register(
                deps,
                Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(map),
                DependentCode::kPrototypeCheckGroup,
            );
        }
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(Map::prototype(map.internal_op_arrow_const_e867b().op_arrow()).base.op_arrow()),
                isolate,
            )),
            DependentCode::kPrototypeCheckGroup,
        );
    }

    /// If the dependency is still valid, returns holder of the constant. Otherwise
    /// returns null.
    /// TODO(neis) Currently, invoking IsValid and then Install duplicates the call
    /// to GetHolderIfValid. Instead, consider letting IsValid change the state
    /// (and store the holder), or merge IsValid and Install.
    #[inline]
    pub unsafe fn GetHolderIfValid(this: *const Self, broker: *mut JSHeapBroker) -> MaybeHandle<JSObject> {
        let mut isolate = JSHeapBroker::isolate(broker);
        let mut prototype =
            Map::prototype(MapRef::object(&raw const (*this).receiver_map_).internal_op_arrow_const_e867b().op_arrow())
                .base;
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
            let object = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                prototype,
                SourceLocation::CurrentIfDebug(),
            );
            // We only support dictionary mode prototypes on the chain for this kind
            // of dependency.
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
                return MaybeHandle::<JSObject>::new_T_39::<JSObject>(internal_handle_T_Isolate_ptr_72_3c72b::<JSObject>(object, isolate));
            } else if result == constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect {
                return MaybeHandle::<JSObject>::new();
            }
            // In case of kNotFound, continue walking up the chain.
            prototype = Map::prototype(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()).base;
        }
        MaybeHandle::<JSObject>::new()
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
        dictionary: internal_Tagged_c3d49<NameDictionary>,
    ) -> ConstantInDictionaryPrototypeChainDependency_GetHolderIfValid_ValidationResult {
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
            *(*this).isolate,
            DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const (*(*this).this_).property_name_)),
        );
        if entry.is_not_found() {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kNotFound;
        }
        let details = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
            DirectHandle<Name>,
            { NameDictionary::kEntryDetailsIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry);
        if details.constness() != property_constness::kConst {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
        }
        let dictionary_value =
            Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                { NameDictionary::kEntryValueIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry);
        // We must be able to detect the case that the property |property_name_|
        // of |holder_| was originally a plain function |constant_| (when creating
        // this dependency) and has since become an accessor whose getter is
        // |constant_|. Therefore, we cannot just look at the property kind of
        // |details|, because that reflects the current situation, not the one
        // when creating this dependency.
        if details.kind() != (*(*this).this_).kind_ {
            return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
        }
        let value: Tagged_Object = if (*(*this).this_).kind_ == property_kind::kAccessor {
            if !IsAccessorPair(dictionary_value) {
                return constant_in_dictionary_prototype_chain_dependency_get_holder_if_valid_validation_result::kFoundIncorrect;
            }
            // Only supporting loading at the moment, so we only ever want the
            // getter.
            AccessorPair::get(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    dictionary_value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                ACCESSOR_GETTER,
            )
        } else {
            dictionary_value
        };
        if value
            .base
            .op_eq::<1>(ObjectRef::object(&raw const (*(*this).this_).constant_).internal_op_deref_const_2e33d().base)
        {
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
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder_).internal_op_arrow_const_e867b().op_arrow()
            as *const HeapObject)
        .base
        .base
        .op_ne::<1>(MapRef::object(&raw const (*this).map_).internal_op_deref_const_a21ff().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), (*this).broker_);
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"Map change detected in ".as_ptr() as *const [i8; 24],
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder_),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                472,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        let current_value = JSObject::RawFastPropertyAt(
            JSObjectRef::object(&raw const (*this).holder_).internal_op_arrow_const_e867b().op_arrow(),
            (*this).index_,
        )
        .base;
        let used_value = ObjectRef::object(&raw const (*this).value_).internal_op_deref_const_2e33d();
        if current_value.base.op_ne::<1>(used_value.base) {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 16>(
                                                    __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                        op_shl_i8_array_ref::<StdoutStream, 36>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_3.live(), {
                                                                    JSHeapBroker::Trace(t_4.p(), (*this).broker_);
                                                                    t_4.live()
                                                                }),
                                                                c"Missing ".as_ptr() as *const [i8; 9],
                                                            ),
                                                            c"Constant property value changed in ".as_ptr()
                                                                as *const [i8; 36],
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder_),
                                                    ),
                                                    c" at FieldIndex ".as_ptr() as *const [i8; 16],
                                                ),
                                                (*this).index_.property_index(),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                481,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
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
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder_).internal_op_arrow_const_e867b().op_arrow()
            as *const HeapObject)
        .base
        .base
        .op_ne::<1>(MapRef::object(&raw const (*this).map_).internal_op_deref_const_a21ff().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), (*this).broker_);
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"Map change detected in ".as_ptr() as *const [i8; 24],
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder_),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                526,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        let current_value = JSObject::RawFastPropertyAt(
            JSObjectRef::object(&raw const (*this).holder_).internal_op_arrow_const_e867b().op_arrow(),
            (*this).index_,
        )
        .base;
        let used_value = (*this).value_;
        // Compare doubles by bit pattern.
        if !IsHeapNumber(current_value)
            || HeapNumber::value_as_bits(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                    current_value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) != used_value.get_bits()
        {
            if JSHeapBroker::tracing_enabled((*this).broker_) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 16>(
                                                    __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                        op_shl_i8_array_ref::<StdoutStream, 43>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_3.live(), {
                                                                    JSHeapBroker::Trace(t_4.p(), (*this).broker_);
                                                                    t_4.live()
                                                                }),
                                                                c"Missing ".as_ptr() as *const [i8; 9],
                                                            ),
                                                            c"Constant Double property value changed in ".as_ptr()
                                                                as *const [i8; 43],
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder_),
                                                    ),
                                                    c" at FieldIndex ".as_ptr() as *const [i8; 16],
                                                ),
                                                (*this).index_.property_index(),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                539,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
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
        const { assert!(ref_traits_JSObject::ref_serialization_kind != ref_serialization_kind::kNeverSerialized) };
        this
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder_).internal_op_arrow_const_e867b().op_arrow()
            as *const HeapObject)
        .base
        .base
        .op_ne::<1>(MapRef::object(&raw const (*this).map_).internal_op_deref_const_a21ff().base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"Map change detected in ".as_ptr() as *const [i8; 24],
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder_),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                589,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        let mut maybe_value = JSObject::DictionaryPropertyAt(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(JSObjectRef::object(&raw const (*this).holder_)),
            (*this).index_,
            Isolate::heap(JSHeapBroker::isolate(broker)),
        );
        if !maybe_value.__Cr_to_bool_const_b2e93() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 50>(
                                                    __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_3.live(), {
                                                                JSHeapBroker::Trace(t_4.p(), broker);
                                                                t_4.live()
                                                            }),
                                                            c"Missing ".as_ptr() as *const [i8; 9],
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder_),
                                                    ),
                                                    c"has a value that might not safe to read at index ".as_ptr()
                                                        as *const [i8; 50],
                                                ),
                                                (*this).index_.as_int(),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                600,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        let this_5 = &raw const (*__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut maybe_value)).base;
        let a_6 = ObjectRef::object(&raw const (*this).value_).internal_op_deref_const_2e33d().base;
        if (*this_5).op_ne::<1>(a_6) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_7, StdoutStream);
                    rt::temp!(t_8, basic_string<i8>);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 47>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 19>(
                                                    __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<JSObject>(
                                                        op_shl_i8_array_ref::<StdoutStream, 36>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_7.live(), {
                                                                    JSHeapBroker::Trace(t_8.p(), broker);
                                                                    t_8.live()
                                                                }),
                                                                c"Missing ".as_ptr() as *const [i8; 9],
                                                            ),
                                                            c"Constant property value changed in ".as_ptr()
                                                                as *const [i8; 36],
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder_),
                                                    ),
                                                    c" at InternalIndex ".as_ptr() as *const [i8; 19],
                                                ),
                                                (*this).index_.as_int(),
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/compilation-dependencies.cc".as_ptr() as *const [i8; 47],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                608,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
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
        !Map::is_deprecated(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(MapRef::object(&raw const (*this).map_)),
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
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        (*this).representation_.Equals(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(
                    MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
                (*this).descriptor_,
            )
            .representation(),
        )
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(
            !Map::is_deprecated(owner.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!owner->is_deprecated()"
        );
        rt::check!(
            (*this).representation_.Equals(
                DescriptorArray::GetDetails(
                    Map::instance_descriptors(owner.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    (*this).descriptor_
                )
                .representation()
            ),
            V8_Fatal,
            c"representation_.Equals(owner->instance_descriptors() ->GetDetails(descriptor_) .representation())"
        );
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(owner),
            DependentCode::kFieldRepresentationGroup,
        );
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
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        ObjectRef::object(&raw const (*this).type_).internal_op_deref_const_2e33d().base.op_eq::<1>(
            DescriptorArray::GetFieldType(
                Map::instance_descriptors(
                    MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
                (*this).descriptor_,
            )
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(
            !Map::is_deprecated(owner.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!owner->is_deprecated()"
        );
        let _cmp = CmpEQImpl_478f(
            ObjectRef::object(&raw const (*this).type_).internal_op_deref_const_2e33d(),
            DescriptorArray::GetFieldType(
                Map::instance_descriptors(owner.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).descriptor_,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*type_.object() == owner->instance_descriptors()->GetFieldType(descriptor_)");
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(owner),
            DependentCode::kFieldTypeGroup,
        );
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
        if Map::is_deprecated(MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        property_constness::kConst
            == DescriptorArray::GetDetails(
                Map::instance_descriptors(
                    MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
                (*this).descriptor_,
            )
            .constness()
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner_);
        rt::check!(
            !Map::is_deprecated(owner.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!owner->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_6562b(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(owner.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).descriptor_,
            )
            .constness(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"PropertyConstness::kConst == owner->instance_descriptors()->GetDetails(descriptor_).constness()"
        );
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(owner),
            DependentCode::kFieldConstGroup,
        );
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
    /// Snapshotted value map for kConstantType heap objects; empty otherwise.
    pub value_map_: OptionalRef<MapRef>,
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
        value_map: OptionalRef<MapRef>,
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
        let cell =
            DirectHandle::<PropertyCell>::internal_new_T_674_f08ef(PropertyCellRef::object(&raw const (*this).cell_));
        // The dependency is never valid if the cell is 'invalidated'. This is
        // marked by setting the value to the hole.
        if PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.op_eq::<1>(
            FactoryBase::<Factory>::internal_property_cell_hole_value_befc0(Isolate::factory(JSHeapBroker::isolate(
                broker,
            ))
                as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ) {
            return false;
        }
        if (*this).type_
            != PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()).cell_type()
            || (*this).read_only_
                != PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .IsReadOnly()
        {
            return false;
        }
        // A same-map store can replace the value between the broker's read of the
        // value and its read of the value's map. The replaced object can then
        // transition without changing the cell details, and the recorded map stays
        // stable, so neither existing check catches it.
        if (*this).value_map_.has_value() {
            let value = PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if !IsHeapObject(value)
                || HeapObject::map(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow())
                    .base
                    .base
                    .op_ne::<1>(
                        MapRef::object(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                            &mut (*this).value_map_.compiler_op_arrow_const_e229c(),
                        ))
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 47>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                __Cr_op_shl_StdoutStream_ref_T_570_f4cff::<PropertyCell>(
                                                    op_shl_i8_array_ref::<StdoutStream, 30>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_1.live(), {
                                                                JSHeapBroker::Trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            c"Missing ".as_ptr() as *const [i8; 9],
                                                        ),
                                                        c"Value map change detected in ".as_ptr() as *const [i8; 30],
                                                    ),
                                                    cell,
                                                ),
                                                c" (".as_ptr() as *const [i8; 3],
                                            ),
                                            c"../../src/compiler/compilation-dependencies.cc".as_ptr()
                                                as *const [i8; 47],
                                        ),
                                        c":".as_ptr() as *const [i8; 2],
                                    ),
                                    869,
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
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
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<PropertyCell>(PropertyCellRef::object(
                &raw const (*this).cell_,
            )),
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
            &if (*this).value_map_.has_value() {
                h.call((*this).value_map_.compiler_op_deref_const_071cb().base.base)
            } else {
                0
            },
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
                OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                    &mut (*this).value_map_.compiler_op_arrow_const_e229c(),
                ) as *const ObjectRef,
                (*zat).value_map_.compiler_op_deref_const_071cb().base.base,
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
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<ContextCell>(ContextCellRef::object(
                &raw const (*this).slot_,
            )),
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
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<ScopeInfo>(ScopeInfoRef::object(
                &raw const (*this).scope_info_,
            )),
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
        let cell =
            DirectHandle::<PropertyCell>::internal_new_T_674_f08ef(PropertyCellRef::object(&raw const (*this).cell_));
        PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(Smi::FromInt(Protectors::kProtectorValid).base)
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<PropertyCell>(PropertyCellRef::object(
                &raw const (*this).cell_,
            )),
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

/// Check that an object slot will not change during compilation.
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
    pub object_: Handle<HeapObject>,
    pub offset_: i32,
    pub value_: Handle<Object>,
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
            Tagged_Object::new_TaggedImpl_1_usize(
                HeapObject::map((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()).base.base,
            )
        } else {
            <TaggedField<Object>>::internal_Relaxed_Load_Tagged_HeapObject_i32_971e8(
                (*this).object_.internal_op_deref_const_34859(),
                (*this).offset_,
            )
        };
        (*this).value_.internal_op_deref_const_2e33d().base.op_eq::<1>(current_value.base)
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
        HeapObject::address((*this).object_.internal_op_arrow_const_3ce6b().op_arrow())
            == HeapObject::address((*zat).object_.internal_op_arrow_const_3ce6b().op_arrow())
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
        let site = DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(AllocationSiteRef::object(
            &raw const (*this).site_,
        ));
        let kind: ElementsKind =
            if AllocationSite::PointsToLiteral(site.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                Map::elements_kind(
                    HeapObject::map(
                        AllocationSite::boilerplate_AcquireLoadTag(
                            site.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            kAcquireLoad,
                        )
                        .op_arrow() as *const HeapObject,
                    )
                    .op_arrow(),
                )
            } else {
                AllocationSite::GetElementsKind(site.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            };
        (*this).kind_ == kind
    }

    #[inline]
    pub unsafe fn Install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::Register(
            deps,
            Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<AllocationSite>(AllocationSiteRef::object(
                &raw const (*this).site_,
            )),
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

/// Only valid if the holder can use direct reads, since validation uses
/// GetOwnConstantElementFromHeap.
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
        let holder = JSObjectRef::object(&raw const (*this).holder_).internal_op_deref_const_a21ff();
        let mut maybe_element = JSObjectRef::GetOwnConstantElementFromHeap(
            &raw const (*this).holder_,
            broker,
            JSObject::elements(holder.op_arrow()),
            JSObject::GetElementsKind(holder.op_arrow()),
            (*this).index_,
        );
        if !maybe_element.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let this_1 = &raw const (*__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut maybe_element)).base;
        let a_2 = ObjectRef::object(&raw const (*this).element_).internal_op_deref_const_2e33d().base;
        (*this_1).op_eq::<1>(a_2)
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
            && Map::construction_counter(
                MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
            ) == 0
        {
            // Slack tracking finished during compilation.
            return false;
        }
        MapRef::UnusedPropertyFields(&raw const (*this).map_)
            == Map::UnusedPropertyFields(
                MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
            )
            && MapRef::GetInObjectProperties(&raw const (*this).map_)
                == Map::GetInObjectProperties(
                    MapRef::object(&raw const (*this).map_).internal_op_arrow_const_e867b().op_arrow(),
                )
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
        if !JSFunction::has_initial_map(
            JSFunctionRef::object(&raw const (*this).function_).internal_op_arrow_const_e867b().op_arrow(),
        ) {
            return false;
        }
        let instance_size = JSFunction::ComputeInstanceSizeWithMinSlack(
            JSFunctionRef::object(&raw const (*this).function_).internal_op_arrow_const_e867b().op_arrow(),
            JSHeapBroker::isolate(broker),
        );
        instance_size == (*this).instance_size_
    }

    #[inline]
    pub unsafe fn PrepareInstall(this: *const Self, broker: *mut JSHeapBroker) {
        JSFunction::CompleteInobjectSlackTrackingIfActive(
            JSFunctionRef::object(&raw const (*this).function_).internal_op_arrow_const_e867b().op_arrow(),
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
    /// Records {dependency} if not null.
    pub unsafe fn RecordDependency(this: *mut Self, dependency: *const CompilationDependency) {
        if !dependency.is_null() {
            unordered_set_d5ea::insert_CompilationDependency_ptr_ref(
                &raw mut (*this).dependencies_.base,
                &raw const dependency,
            );
        }
    }

    /// Return the initial map of {function} and record the assumption that it
    /// stays the initial map.
    pub unsafe fn DependOnInitialMap(this: *mut Self, function: JSFunctionRef) -> MapRef {
        let map = JSFunctionRef::initial_map(&raw const function, (*this).broker_);
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<InitialMapDependency>(
                (*this).zone_,
                InitialMapDependency::new((*this).broker_, function, map),
            ) as *const CompilationDependency,
        );
        map
    }

    /// Return the "prototype" property of the given function and record the
    /// assumption that it doesn't change.
    pub unsafe fn DependOnPrototypeProperty(this: *mut Self, function: JSFunctionRef) -> HeapObjectRef {
        let prototype = JSFunctionRef::instance_prototype(&raw const function, (*this).broker_);
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<PrototypePropertyDependency>(
                (*this).zone_,
                PrototypePropertyDependency::new((*this).broker_, function, prototype.base),
            ) as *const CompilationDependency,
        );
        prototype
    }

    /// Record the assumption that {map} stays stable.
    pub unsafe fn DependOnStableMap(this: *mut Self, map: MapRef) {
        if MapRef::CanTransition(&raw const map) {
            Self::RecordDependency(
                this,
                Zone::internal_New_T_102_41a51::<StableMapDependency>((*this).zone_, StableMapDependency::new(map))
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
    /// If PropertyKind is kData, |constant| is the value of the property in
    /// question. In case of PropertyKind::kAccessor, |constant| is the accessor
    /// function (i.e., getter or setter) itself, not the overall AccessorPair.
    pub unsafe fn DependOnConstantInDictionaryPrototypeChain(
        this: *mut Self,
        receiver_map: MapRef,
        property_name: NameRef,
        constant: ObjectRef,
        kind: PropertyKind,
    ) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ConstantInDictionaryPrototypeChainDependency>(
                (*this).zone_,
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
    pub unsafe fn DependOnFieldConstness(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> PropertyConstness {
        let constness = MapRef::GetPropertyDetails(&raw const map, (*this).broker_, descriptor).constness();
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
            Zone::internal_New_T_102_41a51::<FieldConstnessDependency>(
                (*this).zone_,
                FieldConstnessDependency::new(map, owner, descriptor),
            ) as *const CompilationDependency,
        );
        property_constness::kConst
    }

    pub unsafe fn FieldConstnessDependencyOffTheRecord(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> __Cr_optional_15d95<*const CompilationDependency> {
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::CanHaveFastTransitionableElementsKind_InstanceType(MapRef::instance_type(&raw const map)) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !MapRef::is_stable(&raw const map) {
                return __Cr_optional_15d95::<*const CompilationDependency>::__Cr_new_686c3();
            }
            Self::DependOnStableMap(this, map);
        }
        __Cr_optional_15d95::<*const CompilationDependency>::new_FieldConstnessDependency_ptr_0(
            Zone::internal_New_T_102_41a51::<FieldConstnessDependency>(
                (*this).zone_,
                FieldConstnessDependency::new(map, owner, descriptor),
            ),
        )
    }

    /// Record the assumption that neither {cell}'s {CellType} changes, nor the
    /// {IsReadOnly()} flag of {cell}'s {PropertyDetails}.
    pub unsafe fn DependOnGlobalProperty(this: *mut Self, cell: PropertyCellRef) {
        let type_ = PropertyCellRef::property_details(&raw const cell).cell_type();
        let read_only = PropertyCellRef::property_details(&raw const cell).IsReadOnly();
        // Read the map through the broker so validation checks the same map the
        // compiler used.
        let mut value_map = OptionalRef::<MapRef>::new();
        if type_ == property_cell_type::kConstantType {
            let value = PropertyCellRef::value(&raw const cell, (*this).broker_);
            if ObjectRef::IsHeapObject(&raw const value) {
                value_map = OptionalRef::<MapRef>::new_MapRef(HeapObjectRef::map(
                    &ObjectRef::AsHeapObject(&raw const value),
                    (*this).broker_,
                ));
            }
        }
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<GlobalPropertyDependency>(
                (*this).zone_,
                GlobalPropertyDependency::new(cell, type_, read_only, value_map),
            ) as *const CompilationDependency,
        );
    }

    /// Record a property assumption in the script context slot.
    pub unsafe fn DependOnContextCell_ContextRef(
        this: *mut Self,
        script_context: ContextRef,
        index: usize,
        state: ContextCell_State,
        broker: *mut JSHeapBroker,
    ) -> bool {
        if !Context::HasContextCells(
            ContextRef::object(&raw const script_context).internal_op_arrow_const_e867b().op_arrow(),
        ) {
            return false;
        }
        let value = ContextRef::get(&raw const script_context, broker, index as i32);
        if !value.to_bool()
            || !ObjectRef::IsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut value.compiler_op_arrow_const_e4f7d(),
            ))
        {
            return false;
        }
        let slot = ObjectRef::AsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut value.compiler_op_arrow_const_e4f7d(),
        ));
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ContextCellDependency>(
                (*this).zone_,
                ContextCellDependency::new(slot, state),
            ) as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn DependOnContextCell(this: *mut Self, slot: ContextCellRef, state: ContextCell_State) -> bool {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ContextCellDependency>(
                (*this).zone_,
                ContextCellDependency::new(slot, state),
            ) as *const CompilationDependency,
        );
        true
    }

    /// Record the assumption that respective contexts do not have context
    /// extension, if true.
    pub unsafe fn DependOnEmptyContextExtension(this: *mut Self, scope_info: ScopeInfoRef) -> bool {
        if !(*v8_flags.p()).empty_context_extension_dep.to_bool() {
            return false;
        }
        if HeapLayout::InReadOnlySpace(ScopeInfoRef::object(&raw const scope_info).internal_op_deref_const_a21ff().base)
            || ScopeInfo::SomeContextHasExtension(
                ScopeInfoRef::object(&raw const scope_info).internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            // There are respective contexts with non-empty context extension, so
            // dynamic checks are required.
            return false;
        }
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<EmptyContextExtensionDependency>(
                (*this).zone_,
                EmptyContextExtensionDependency::new(scope_info),
            ) as *const CompilationDependency,
        );
        true
    }

    /// Return the validity of the given protector and, if true, record the
    /// assumption that the protector remains valid.
    pub unsafe fn DependOnProtector(this: *mut Self, cell: PropertyCellRef) -> bool {
        PropertyCellRef::CacheAsProtector(&raw const cell, (*this).broker_);
        if ObjectRef::AsSmi(&PropertyCellRef::value(&raw const cell, (*this).broker_)) != Protectors::kProtectorValid {
            return false;
        }
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ProtectorDependency>((*this).zone_, ProtectorDependency::new(cell))
                as *const CompilationDependency,
        );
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

    /// Convenience wrappers around {DependOnProtector}.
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

    /// Record the assumption that {site}'s {ElementsKind} doesn't change.
    pub unsafe fn DependOnElementsKind(this: *mut Self, site: AllocationSiteRef) {
        let kind: ElementsKind = if AllocationSiteRef::PointsToLiteral(&raw const site) {
            MapRef::elements_kind(&HeapObjectRef::map(
                &mut AllocationSiteRef::boilerplate(&raw const site, (*this).broker_).compiler_value_const_7dc3a()
                    as *mut JSObjectRef as *const HeapObjectRef,
                (*this).broker_,
            ))
        } else {
            AllocationSiteRef::GetElementsKind(&raw const site)
        };
        if AllocationSite::ShouldTrack(kind) {
            Self::RecordDependency(
                this,
                Zone::internal_New_T_102_41a51::<ElementsKindDependency>(
                    (*this).zone_,
                    ElementsKindDependency::new(site, kind),
                ) as *const CompilationDependency,
            );
        }
    }

    /// Check that an object slot will not change during compilation.
    pub unsafe fn DependOnObjectSlotValue(this: *mut Self, object: HeapObjectRef, offset: i32, value: ObjectRef) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ObjectSlotValueDependency>(
                (*this).zone_,
                ObjectSlotValueDependency::new(object, offset, value),
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantElement(this: *mut Self, holder: JSObjectRef, index: u32, element: ObjectRef) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<OwnConstantElementDependency>(
                (*this).zone_,
                OwnConstantElementDependency::new(holder, index, element),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given property.
    pub unsafe fn DependOnOwnConstantDataProperty(
        this: *mut Self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<OwnConstantDataPropertyDependency>(
                (*this).zone_,
                OwnConstantDataPropertyDependency::new((*this).broker_, holder, map, index, value),
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn DependOnOwnConstantDoubleProperty(
        this: *mut Self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: Float64,
    ) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<OwnConstantDoublePropertyDependency>(
                (*this).zone_,
                OwnConstantDoublePropertyDependency::new((*this).broker_, holder, map, index, value),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given dictionary property.
    pub unsafe fn DependOnOwnConstantDictionaryProperty(
        this: *mut Self,
        holder: JSObjectRef,
        index: InternalIndex,
        value: ObjectRef,
    ) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<OwnConstantDictionaryPropertyDependency>(
                (*this).zone_,
                OwnConstantDictionaryPropertyDependency::new((*this).broker_, holder, index, value),
            ) as *const CompilationDependency,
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
    pub unsafe fn Commit(this: *mut Self, code: Handle<Code>) -> bool {
        if !Self::PrepareInstall(this) {
            return false;
        }
        {
            rt::local!(pending_deps, PendingDependencies);
            PendingDependencies::ctor(pending_deps, (*this).zone_);
            let mut begin_1 = unordered_set_d5ea::__Cr_begin_cd7a7(&raw mut (*this).dependencies_.base);
            let end_1 = unordered_set_d5ea::__Cr_end_03469(&raw mut (*this).dependencies_.base);
            while __Cr_op_ne_T_T_abc4b::<*const CompilationDependency, *const CompilationDependency>(begin_1, end_1) {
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
                    unordered_set_d5ea::__Cr_clear_a9a21(&raw mut (*this).dependencies_.base);
                    return false;
                }
                ((**(dep as *const *const CompilationDependency_vtable)).Install)(dep, (*this).broker_, pending_deps);
                __hash_const_iterator_fc21::op_inc(&raw mut begin_1);
            }
            PendingDependencies::InstallAll(pending_deps, JSHeapBroker::isolate((*this).broker_), code);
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
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kForced),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
            );
        }
        unordered_set_d5ea::__Cr_clear_a9a21(&raw mut (*this).dependencies_.base);
        true
    }

    pub unsafe fn PrepareInstall(this: *mut Self) -> bool {
        if (*v8_flags.p()).predictable.to_bool() {
            return Self::PrepareInstallPredictable(this);
        }
        let mut begin_1 = unordered_set_d5ea::__Cr_begin_cd7a7(&raw mut (*this).dependencies_.base);
        let end_1 = unordered_set_d5ea::__Cr_end_03469(&raw mut (*this).dependencies_.base);
        while __Cr_op_ne_T_T_abc4b::<*const CompilationDependency, *const CompilationDependency>(begin_1, end_1) {
            let dep = *begin_1.op_deref();
            if !((**(dep as *const *const CompilationDependency_vtable)).IsValid)(dep, (*this).broker_) {
                if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
                    TraceInvalidCompilationDependency((*this).broker_, dep);
                }
                unordered_set_d5ea::__Cr_clear_a9a21(&raw mut (*this).dependencies_.base);
                return false;
            }
            ((**(dep as *const *const CompilationDependency_vtable)).PrepareInstall)(dep, (*this).broker_);
            __hash_const_iterator_fc21::op_inc(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn PrepareInstallPredictable(this: *mut Self) -> bool {
        rt::check!((*v8_flags.p()).predictable.to_bool(), V8_Fatal, c"v8_flags.predictable");
        rt::local!(deps, vector_const_CompilationDependency_ptr);
        vector_const_CompilationDependency_ptr::__Cr_ctor_T_T_211_eed57(
            deps,
            unordered_set_d5ea::__Cr_begin_cd7a7(&raw mut (*this).dependencies_.base),
            unordered_set_d5ea::__Cr_end_03469(&raw mut (*this).dependencies_.base),
        );
        let _deps = rt::guard(deps);
        sort_ff75(
            vector_const_CompilationDependency_ptr::begin(deps),
            vector_const_CompilationDependency_ptr::end(deps),
        );
        for dep in rt::values(
            vector_const_CompilationDependency_ptr::begin(deps).__i_,
            vector_const_CompilationDependency_ptr::end(deps).__i_,
        ) {
            if !((**(dep as *const *const CompilationDependency_vtable)).IsValid)(dep, (*this).broker_) {
                if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
                    TraceInvalidCompilationDependency((*this).broker_, dep);
                }
                unordered_set_d5ea::__Cr_clear_a9a21(&raw mut (*this).dependencies_.base);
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
    /// For each given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn DependOnStablePrototypeChains(
        this: *mut Self,
        receiver_maps: *const ZoneVector<MapRef>,
        start: WhereToStart,
        last_prototype: OptionalRef<JSObjectRef>,
    ) {
        for receiver_map in
            rt::values(ZoneVector::<MapRef>::begin_const(receiver_maps), ZoneVector::<MapRef>::end_const(receiver_maps))
        {
            Self::DependOnStablePrototypeChain(this, receiver_map, start, last_prototype);
        }
    }

    /// For the given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn DependOnStablePrototypeChain(
        this: *mut Self,
        mut receiver_map: MapRef,
        start: WhereToStart,
        last_prototype: OptionalRef<JSObjectRef>,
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
            receiver_map = JSFunctionRef::initial_map(&constructor.compiler_value_const_ac41e(), (*this).broker_);
        }
        if start == kStartAtReceiver {
            Self::DependOnStableMap(this, receiver_map);
        }
        let mut map = receiver_map;
        loop {
            let proto = MapRef::prototype(&raw const map, (*this).broker_);
            if !ObjectRef::IsJSObject(&raw const proto.base) {
                let _cmp = base_CmpEQImpl_T_T_424_b1995(
                    MapRef::oddball_type(&HeapObjectRef::map(&raw const proto, (*this).broker_), (*this).broker_),
                    oddball_type::kNull,
                );
                rt::check!(_cmp, V8_Fatal, c"proto.map(broker_).oddball_type(broker_) == OddballType::kNull");
                break;
            }
            map = HeapObjectRef::map(&raw const proto, (*this).broker_);
            Self::DependOnStableMap(this, map);
            if last_prototype.has_value()
                && ObjectRef::equals(
                    &raw const proto.base,
                    last_prototype.compiler_op_deref_const_42eec().base.base.base,
                )
            {
                break;
            }
        }
    }

    /// Like DependOnElementsKind but also applies to all nested allocation sites.
    pub unsafe fn DependOnElementsKinds(this: *mut Self, site: AllocationSiteRef) {
        let mut current = site;
        loop {
            Self::DependOnElementsKind(this, current);
            if !ObjectRef::IsAllocationSite(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_)) {
                break;
            }
            current = ObjectRef::AsAllocationSite(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ObjectRef::AsSmi(&AllocationSiteRef::nested_site(&raw const current, (*this).broker_)),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"current.nested_site(broker_).AsSmi() == 0");
    }

    pub unsafe fn DependOnConsistentJSFunctionView(this: *mut Self, function: JSFunctionRef) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<ConsistentJSFunctionViewDependency>(
                (*this).zone_,
                ConsistentJSFunctionViewDependency::new(function),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that slack tracking for {map} doesn't change during
    /// compilation. This gives no guarantees about slack tracking changes after
    /// the compilation is finished (ie, it Validates the dependency, but doesn't
    /// Install anything).
    pub unsafe fn DependOnNoSlackTrackingChange(this: *mut Self, map: MapRef) {
        if MapRef::construction_counter(&raw const map) == 0 {
            return;
        }
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<NoSlackTrackingChangeDependency>(
                (*this).zone_,
                NoSlackTrackingChangeDependency::new(map),
            ) as *const CompilationDependency,
        );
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
    /// Predict the final instance size for {function}'s initial map and record
    /// the assumption that this prediction is correct. In addition, register
    /// the initial map dependency. This method returns the {function}'s the
    /// predicted minimum slack instance size count (wrapped together with
    /// the corresponding in-object property count for convenience).
    pub unsafe fn DependOnInitialMapInstanceSizePrediction(
        this: *mut Self,
        function: JSFunctionRef,
    ) -> SlackTrackingPrediction {
        let initial_map = Self::DependOnInitialMap(this, function);
        let instance_size = JSFunctionRef::InitialMapInstanceSizeWithMinSlack(&raw const function, (*this).broker_);
        // Currently, we always install the prediction dependency. If this turns out
        // to be too expensive, we can only install the dependency if slack
        // tracking is active.
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<InitialMapInstanceSizePredictionDependency>(
                (*this).zone_,
                InitialMapInstanceSizePredictionDependency::new(function, instance_size),
            ) as *const CompilationDependency,
        );
        let _cmp = CmpLEImpl_i32_i32(
            instance_size,
            MapRef::instance_size(&JSFunctionRef::initial_map(&raw const function, (*this).broker_)),
        );
        rt::check!(_cmp, V8_Fatal, c"instance_size <= function.initial_map(broker_).instance_size()");
        {
            rt::local!(v_1, SlackTrackingPrediction);
            SlackTrackingPrediction::ctor(v_1, initial_map, instance_size);
            *v_1
        }
    }

    // The methods below allow for gathering dependencies without actually
    // recording them. They can be recorded at a later time via RecordDependency
    // (or they can be ignored).

    /// Gather the assumption that {target_map} can be transitioned to, i.e., that
    /// it does not become deprecated.
    pub unsafe fn TransitionDependencyOffTheRecord(
        this: *const Self,
        target_map: MapRef,
    ) -> *const CompilationDependency {
        if MapRef::CanBeDeprecated(&raw const target_map) {
            Zone::internal_New_T_102_41a51::<TransitionDependency>((*this).zone_, TransitionDependency::new(target_map))
                as *const CompilationDependency
        } else {
            std::ptr::null::<CompilationDependency>()
        }
    }

    /// Gather the assumption that the field representation of a field does not
    /// change. The field is identified by the arguments.
    pub unsafe fn FieldRepresentationDependencyOffTheRecord(
        this: *const Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) -> *const CompilationDependency {
        Zone::internal_New_T_102_41a51::<FieldRepresentationDependency>(
            (*this).zone_,
            FieldRepresentationDependency::new(map, owner, descriptor, representation),
        ) as *const CompilationDependency
    }

    /// Gather the assumption that the field type of a field does not change. The
    /// field is identified by the arguments.
    pub unsafe fn FieldTypeDependencyOffTheRecord(
        this: *const Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        type_: ObjectRef,
    ) -> *const CompilationDependency {
        Zone::internal_New_T_102_41a51::<FieldTypeDependency>(
            (*this).zone_,
            FieldTypeDependency::new(map, owner, descriptor, type_),
        ) as *const CompilationDependency
    }

    pub unsafe fn DependOnFieldRepresentation(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) {
        Self::RecordDependency(
            this,
            Zone::internal_New_T_102_41a51::<FieldRepresentationDependency>(
                (*this).zone_,
                FieldRepresentationDependency::new(map, owner, descriptor, representation),
            ) as *const CompilationDependency,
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

/// Collects and installs dependencies of the code that is being generated.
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
