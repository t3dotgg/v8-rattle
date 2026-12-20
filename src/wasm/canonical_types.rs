// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/canonical-types.cc, src/wasm/canonical-types.h

use crate::include::v8_callbacks::OOMDetails;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::bind_front::{bind_front_member_5c18, bind_front_member_bf5a};
use crate::src::base::bounds::IsInRange_u32_u32;
use crate::src::base::hashing::{Hasher, kCollidingHash};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::string_format::{
    FormattedString, FormattedString_i8_array_usize_i8_array_u32, base_FormattedString_i8_array_7268a,
    base_FormattedString_i8_array_usize_8d4bb, base_FormattedString_i8_array_usize_i8_array_24c8d,
    base_FormattedString_i8_array_usize_i8_array_47afb, base_FormattedString_i8_array_usize_i8_array_ed8e1,
};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag, op_eq_SharedFlag_ref};
use crate::src::base::vector::{Vector_CanonicalType, Vector_const_CanonicalType};
use crate::src::codegen::signature::{
    FunctionSig, SignatureBuilder_CanonicalSig_CanonicalValueType, Signature_CanonicalValueType,
};
use crate::src::common::globals::{AllocationType, allocation_type};
use crate::src::copies::base::logging::{
    CmpEQImpl_usize_i32, CmpGTImpl_u32_u32, CmpLTImpl_u32_u32, base_CmpEQImpl_Kind_Kind_Kind_Kind_424_30a40,
};
use crate::src::copies::lib::__algorithm::equal::{equal_42e3, equal_5cc3, equal_const_bool_ptr_const_bool_ptr};
use crate::src::copies::lib::__atomic::atomic::{
    __atomic_base_Segment_ptr_0, __atomic_base_const_CanonicalType_ptr_0, atomic_Segment_ptr,
    atomic_const_CanonicalType_ptr,
};
use crate::src::copies::lib::__hash_table::{op_eq___hash_const_iterator_0783_ref, op_eq___hash_const_iterator_fe00_ref};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::copies::lib::__vector::vector::{vector_CanonicalTypeIndex, vector_TypeDefinition};
use crate::src::copies::lib::array::{array_i8_53, array_i8_56, array_i8_58};
use crate::src::copies::lib::tuple::{
    __tuple_impl_60de, __tuple_impl_baca, __tuple_leaf_0_CanonicalTypeIndex_0, __tuple_leaf_1_CanonicalValueType_0,
    __tuple_leaf_1_usize_0, __tuple_leaf_2_SharedFlag_0, __tuple_leaf_2_usize_0,
    __tuple_leaf_3_const_CanonicalValueType_ptr_0, get_0_dc49, get_0_e392, get_1_98c2, get_1_9b52, get_2_583c,
    get_2_d253, get_3_c0bb, tuple_6b63, tuple_76e5,
};
use crate::src::copies::lib::unordered_set::{unordered_set_29da, unordered_set_CanonicalGroup_470c};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle_WeakFixedArray;
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_WeakFixedArray};
use crate::src::heap::heap::Heap;
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::maybe_object::ClearedValue;
use crate::src::objects::slots::MemsetTagged_CompressedMaybeObjectSlot;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_WeakFixedArray};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::std_object_sizes::{
    ContentSize_3a1d, ContentSize_CanonicalGroup_2440, ContentSize_CanonicalTypeIndex,
};
use crate::src::wasm::struct_types::{
    CanonicalArrayType, CanonicalContType, CanonicalStructType, StructType, StructTypeBase,
    StructTypeBase_BuilderImpl_6254,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalSig_Builder, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, TypeIndex, ValueType,
    ValueTypeBase, kNoSuperType, kNoType,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_limits::kV8MaxWasmTypes;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::{Zone, ZoneSnapshot};

pub unsafe fn GetTypeCanonicalizer() -> *mut TypeCanonicalizer { WasmEngine::type_canonicalizer(GetWasmEngine()) }

impl TypeCanonicalizer {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).canonical_supertypes_ = vector_CanonicalTypeIndex::new();
        (*this).canonical_groups_ = unordered_set_CanonicalGroup_470c::new();
        (*this).canonical_singleton_groups_ = unordered_set_29da::new();
        TypeCanonicalizer_CanonicalTypeVector::ctor(&raw mut (*this).canonical_types_);
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"canonical type zone".as_ptr());
        Mutex::ctor(&raw mut (*this).mutex_);
        Self::AddPredefinedTypes(this);
    }

    pub unsafe fn AddRecursiveGroup_WasmModule_ptr(this: *mut Self, module: *mut WasmModule, size: u32) {
        if size == 0 {
            return;
        }
        // If the caller knows statically that {size == 1}, it should have called
        // {AddRecursiveSingletonGroup} directly. For cases where this is not
        // statically determined we add this dispatch here.
        if size == 1 {
            Self::AddRecursiveSingletonGroup(this, module);
            return;
        }
        let start_index: u32 = (vector_TypeDefinition::size(&raw const (*module).types) as u32).wrapping_sub(size);
        // Multiple threads could try to register recursive groups concurrently.
        // TODO(manoskouk): Investigate if we can fine-grain the synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // Compute the first canonical index in the recgroup in the case that it does
        // not already exist.
        if size as usize
            > kMaxCanonicalTypes.wrapping_sub(vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_))
        {
            let oom_detail = base_FormattedString_i8_array_usize_i8_array_24c8d::op_shl_u32_ref(
                &base_FormattedString_i8_array_usize_8d4bb::base_op_shl_i8_array_ref_i8_array_ref_const_159_ce90a(
                    &base_FormattedString_i8_array_7268a::op_shl_usize(
                        &FormattedString::base_op_shl_i8_array_ref_i8_array_ref_const_159_4ba60(
                            &FormattedString::new(),
                            c"Previously: ".as_ptr() as *const [i8; 13],
                        ),
                        vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_),
                    ),
                    c", adding: ".as_ptr() as *const [i8; 11],
                ),
                size,
            );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array_i8_53::data(&mut FormattedString_i8_array_usize_i8_array_u32::PrintToArray(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        let first_new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex { index: vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_) as u32 },
        };
        // Create a snapshot of the zone; this will be restored in case we find a
        // matching recursion group.
        let zone_snapshot = Zone::Snapshot(&raw const (*this).zone_);
        let mut group =
            TypeCanonicalizer_CanonicalGroup::new(&raw mut (*this).zone_, size as usize, first_new_canonical_index);
        let mut i: u32 = 0;
        while i < size {
            let mut t_3: TypeCanonicalizer_CanonicalType = Self::CanonicalizeTypeDef(
                this,
                module,
                ModuleTypeIndex { base: TypeIndex { index: start_index } },
                first_new_canonical_index,
                i,
            );
            TypeCanonicalizer_CanonicalType::op_assign(group.types.op_index(i as usize), &raw mut t_3);
            i = i.wrapping_add(1);
        }
        let canonical_index = Self::FindCanonicalGroup(this, &raw const group);
        if canonical_index.base.valid() {
            // Delete zone memory from {CanonicalizeTypeDef} and {CanonicalGroup}.
            ZoneSnapshot::Restore(&raw const zone_snapshot, &raw mut (*this).zone_);
            // Identical group found. Map new types to the old types's canonical
            // representatives.
            let mut i: u32 = 0;
            while i < size {
                let existing_type_index =
                    CanonicalTypeIndex { base: TypeIndex { index: canonical_index.base.index.wrapping_add(i) } };
                *vector_CanonicalTypeIndex::op_index(
                    &raw mut (*module).isorecursive_canonical_type_ids,
                    start_index.wrapping_add(i) as usize,
                ) = existing_type_index;
                i = i.wrapping_add(1);
            }
            return;
        }
        vector_CanonicalTypeIndex::resize(
            &raw mut (*this).canonical_supertypes_,
            first_new_canonical_index.base.index.wrapping_add(size) as usize,
        );
        TypeCanonicalizer_CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types_,
            first_new_canonical_index.base.index.wrapping_add(size),
            &raw mut (*this).zone_,
        );
        let mut i: u32 = 0;
        while i < size {
            let canonical_type: *mut TypeCanonicalizer_CanonicalType = group.types.op_index(i as usize);
            let canonical_id =
                CanonicalTypeIndex { base: TypeIndex { index: first_new_canonical_index.base.index.wrapping_add(i) } };
            TypeCanonicalizer_CanonicalTypeVector::set(&raw mut (*this).canonical_types_, canonical_id, canonical_type);
            *vector_CanonicalTypeIndex::op_index(
                &raw mut (*this).canonical_supertypes_,
                canonical_id.base.index as usize,
            ) = (*canonical_type).supertype;
            *vector_CanonicalTypeIndex::op_index(
                &raw mut (*module).isorecursive_canonical_type_ids,
                start_index.wrapping_add(i) as usize,
            ) = canonical_id;
            i = i.wrapping_add(1);
        }
        unordered_set_CanonicalGroup_470c::emplace_CanonicalGroup_ref(
            &raw mut (*this).canonical_groups_,
            &raw mut group,
        );
    }

    pub unsafe fn AddRecursiveSingletonGroup(this: *mut Self, module: *mut WasmModule) {
        let type_index = vector_TypeDefinition::size(&raw const (*module).types).wrapping_sub(1) as u32;
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_) == kMaxCanonicalTypes {
            let oom_detail =
                base_FormattedString_i8_array_usize_8d4bb::base_op_shl_i8_array_ref_i8_array_ref_const_159_807c2(
                    &base_FormattedString_i8_array_7268a::op_shl_usize(
                        &FormattedString::base_op_shl_i8_array_ref_i8_array_ref_const_159_4ba60(
                            &FormattedString::new(),
                            c"Previously: ".as_ptr() as *const [i8; 13],
                        ),
                        vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_),
                    ),
                    c", adding: 1 (singleton)".as_ptr() as *const [i8; 24],
                );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array_i8_56::data(&mut base_FormattedString_i8_array_usize_i8_array_ed8e1::PrintToArray(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        let new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex { index: vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_) as u32 },
        };
        // Snapshot the zone before allocating the new type; the zone will be reset if
        // we find an identical type.
        let zone_snapshot = Zone::Snapshot(&raw const (*this).zone_);
        let type_ = Self::CanonicalizeTypeDef(
            this,
            module,
            ModuleTypeIndex { base: TypeIndex { index: type_index } },
            new_canonical_index,
            0,
        );
        let mut group = TypeCanonicalizer_CanonicalSingletonGroup { type_, index: new_canonical_index };
        let index = Self::FindCanonicalGroup_CanonicalSingletonGroup_ref(this, &raw const group);
        if index.base.valid() {
            ZoneSnapshot::Restore(&raw const zone_snapshot, &raw mut (*this).zone_);
            *vector_CanonicalTypeIndex::op_index(
                &raw mut (*module).isorecursive_canonical_type_ids,
                type_index as usize,
            ) = index;
            return;
        }
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups_}
        // creates a long-lived zone-allocated copy of it.
        let stored_group = unordered_set_29da::emplace_CanonicalSingletonGroup_ref(
            &raw mut (*this).canonical_singleton_groups_,
            &raw mut group,
        )
        .first;
        vector_CanonicalTypeIndex::__Cr_push_back_CanonicalTypeIndex_ref_5b7c4(
            &raw mut (*this).canonical_supertypes_,
            &raw const type_.supertype,
        );
        TypeCanonicalizer_CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types_,
            new_canonical_index.base.index.wrapping_add(1),
            &raw mut (*this).zone_,
        );
        TypeCanonicalizer_CanonicalTypeVector::set(
            &raw mut (*this).canonical_types_,
            new_canonical_index,
            &raw const (*stored_group.op_arrow()).type_,
        );
        *vector_CanonicalTypeIndex::op_index(&raw mut (*module).isorecursive_canonical_type_ids, type_index as usize) =
            new_canonical_index;
    }

    pub unsafe fn AddRecursiveGroup(this: *mut Self, sig: *const FunctionSig) -> CanonicalTypeIndex {
        let kFinal: bool = true;
        // Because of the checks above, we can treat the type_def as canonical.
        // TODO(366180605): It would be nice to not have to rely on a cast here.
        // Is there a way to avoid it? In the meantime, these asserts provide at
        // least partial assurances that the cast is safe:
        let mut canonical = TypeCanonicalizer_CanonicalType::new(
            sig as *const CanonicalSig,
            CanonicalTypeIndex { base: kNoSuperType.base },
            kFinal,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_) == kMaxCanonicalTypes {
            let oom_detail =
                base_FormattedString_i8_array_usize_8d4bb::base_op_shl_i8_array_ref_i8_array_ref_const_159_bfc89(
                    &base_FormattedString_i8_array_7268a::op_shl_usize(
                        &FormattedString::base_op_shl_i8_array_ref_i8_array_ref_const_159_4ba60(
                            &FormattedString::new(),
                            c"Previously: ".as_ptr() as *const [i8; 13],
                        ),
                        vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_),
                    ),
                    c", adding: 1 (functionsig)".as_ptr() as *const [i8; 26],
                );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array_i8_58::data(&mut base_FormattedString_i8_array_usize_i8_array_47afb::PrintToArray(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        // Fast path lookup before canonicalizing (== copying into the
        // TypeCanonicalizer's zone) the function signature.
        let new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex { index: vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_) as u32 },
        };
        let index = Self::FindCanonicalGroup_CanonicalSingletonGroup_ref(
            this,
            &TypeCanonicalizer_CanonicalSingletonGroup { type_: canonical, index: new_canonical_index },
        );
        if index.base.valid() {
            return index;
        }
        // Copy into this class's zone to store this as a new canonical function type.
        let mut builder = CanonicalSig_Builder::new(
            &raw mut (*this).zone_,
            FunctionSig::return_count(sig),
            FunctionSig::parameter_count(sig),
        );
        let range_1 = FunctionSig::returns(sig);
        for ret_ in rt::values(range_1.begin(), range_1.end()) {
            SignatureBuilder_CanonicalSig_CanonicalValueType::AddReturn(
                &raw mut builder.base,
                CanonicalValueType { base: ret_.base },
            );
        }
        let range_2 = FunctionSig::parameters(sig);
        for param in rt::values(range_2.begin(), range_2.end()) {
            SignatureBuilder_CanonicalSig_CanonicalValueType::AddParam(
                &raw mut builder.base,
                CanonicalValueType { base: param.base },
            );
        }
        canonical.function_sig = CanonicalSig_Builder::Get(&raw const builder, new_canonical_index);
        let mut group = TypeCanonicalizer_CanonicalSingletonGroup { type_: canonical, index: new_canonical_index };
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups_}
        // creates a long-lived zone-allocated copy of it.
        let stored_group: *const TypeCanonicalizer_CanonicalSingletonGroup =
            unordered_set_29da::emplace_CanonicalSingletonGroup_ref(
                &raw mut (*this).canonical_singleton_groups_,
                &raw mut group,
            )
            .first
            .op_deref();
        vector_CanonicalTypeIndex::__Cr_push_back_CanonicalTypeIndex_ref_db6b9(
            &raw mut (*this).canonical_supertypes_,
            &mut CanonicalTypeIndex { base: kNoSuperType.base },
        );
        TypeCanonicalizer_CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types_,
            new_canonical_index.base.index.wrapping_add(1),
            &raw mut (*this).zone_,
        );
        TypeCanonicalizer_CanonicalTypeVector::set(
            &raw mut (*this).canonical_types_,
            new_canonical_index,
            &raw const (*stored_group).type_,
        );
        new_canonical_index
    }

    pub unsafe fn LookupFunctionSignature(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalSig {
        let type_ = TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp =
            base_CmpEQImpl_Kind_Kind_Kind_Kind_424_30a40((*type_).kind, TypeCanonicalizer_CanonicalType::kFunction);
        rt::check!(_cmp, V8_Fatal, c"type->kind == CanonicalType::kFunction");
        (*type_).function_sig
    }

    pub unsafe fn LookupStruct(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalStructType {
        let type_ = TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp =
            base_CmpEQImpl_Kind_Kind_Kind_Kind_424_30a40((*type_).kind, TypeCanonicalizer_CanonicalType::kStruct);
        rt::check!(_cmp, V8_Fatal, c"type->kind == CanonicalType::kStruct");
        *(*type_).struct_type()
    }

    pub unsafe fn LookupArray(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalArrayType {
        let type_ = TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_30a40((*type_).kind, TypeCanonicalizer_CanonicalType::kArray);
        rt::check!(_cmp, V8_Fatal, c"type->kind == CanonicalType::kArray");
        *(*type_).array_type()
    }

    pub unsafe fn AddPredefinedSingletonGroup(
        this: *mut Self,
        index: CanonicalTypeIndex,
        type_: *const TypeCanonicalizer_CanonicalType,
    ) {
        let mut group = TypeCanonicalizer_CanonicalSingletonGroup { type_: *type_, index };
        let stored_group: *const TypeCanonicalizer_CanonicalSingletonGroup =
            unordered_set_29da::emplace_CanonicalSingletonGroup_ref(
                &raw mut (*this).canonical_singleton_groups_,
                &raw mut group,
            )
            .first
            .op_deref();
        TypeCanonicalizer_CanonicalTypeVector::set(
            &raw mut (*this).canonical_types_,
            index,
            &raw const (*stored_group).type_,
        );
        vector_CanonicalTypeIndex::emplace_back_CanonicalTypeIndex(
            &raw mut (*this).canonical_supertypes_,
            &mut CanonicalTypeIndex { base: kNoSuperType.base },
        );
    }

    pub unsafe fn AddPredefinedTypes(this: *mut Self) {
        // Array types.
        TypeCanonicalizer_CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types_,
            Self::kNumberOfPredefinedTypes,
            &raw mut (*this).zone_,
        );
        for at_1 in rt::each_in(TypeCanonicalizer_AddPredefinedTypes_kPredefinedArrayTypes.p()) {
            let mut parts = *at_1;
            let index: *mut CanonicalTypeIndex = get_0_dc49(&raw mut parts);
            let element_type: *mut CanonicalValueType = get_1_9b52(&raw mut parts);
            let sharedness: *mut SharedFlag = get_2_d253(&raw mut parts);
            let type_ = Zone::New_19ab(
                &raw mut (*this).zone_,
                element_type,
                TypeCanonicalizer_AddPredefinedTypes_kMutable_.p(),
                sharedness,
            );
            Self::AddPredefinedSingletonGroup(
                this,
                *index,
                &TypeCanonicalizer_CanonicalType::new_CanonicalArrayType_ptr(
                    type_,
                    TypeCanonicalizer_AddPredefinedTypes_kNoSuper,
                    TypeCanonicalizer_AddPredefinedTypes_kFinal,
                    *sharedness,
                ),
            );
        }
        // Signature types.
        for at_2 in rt::each_in(TypeCanonicalizer_AddPredefinedTypes_kPredefinedSigs.p()) {
            let mut parts_2 = *at_2;
            let index: *mut CanonicalTypeIndex = get_0_e392(&raw mut parts_2);
            let return_count: *mut usize = get_1_98c2(&raw mut parts_2);
            let parameter_count: *mut usize = get_2_583c(&raw mut parts_2);
            let reps: *mut *const CanonicalValueType = get_3_c0bb(&raw mut parts_2);
            let type_ = Zone::New_CanonicalSig_523b(&raw mut (*this).zone_, return_count, parameter_count, reps, index);
            Self::AddPredefinedSingletonGroup(
                this,
                *index,
                &TypeCanonicalizer_CanonicalType::new(
                    type_,
                    TypeCanonicalizer_AddPredefinedTypes_kNoSuper,
                    TypeCanonicalizer_AddPredefinedTypes_kFinal,
                    SharedFlag::base_new_bool_ref_758fd(false),
                ),
            );
        }
    }
}

pub const TypeCanonicalizer_AddPredefinedTypes_kFinal: bool = true;

pub const TypeCanonicalizer_AddPredefinedTypes_kNoSuper: CanonicalTypeIndex =
    CanonicalTypeIndex { base: TypeIndex { index: u32::MAX } };

// Array types.
pub static TypeCanonicalizer_AddPredefinedTypes_kPredefinedArrayTypes: rt::Const<[tuple_6b63; 6]> = rt::Const::new([
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 0 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 14368 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: false } },
        },
    },
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 1 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 14368 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: true } },
        },
    },
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 2 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 14880 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: false } },
        },
    },
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 3 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 14880 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: true } },
        },
    },
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 4 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 6149 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: false } },
        },
    },
    tuple_6b63 {
        __base_: __tuple_impl_baca {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 5 } },
            },
            base___tuple_leaf_1_CanonicalValueType_0: __tuple_leaf_1_CanonicalValueType_0 {
                __value_: CanonicalValueType { base: ValueTypeBase { bit_field_: 5189 } },
            },
            base___tuple_leaf_2_SharedFlag_0: __tuple_leaf_2_SharedFlag_0 { __value_: SharedFlag { value_: false } },
        },
    },
]);

pub const TypeCanonicalizer_AddPredefinedTypes_kMutable: bool = true;

pub static TypeCanonicalizer_AddPredefinedTypes_kMutable_: rt::Const<bool> =
    rt::Const::new(TypeCanonicalizer_AddPredefinedTypes_kMutable);

// Signature types.
pub const TypeCanonicalizer_AddPredefinedTypes_kRefExtern: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 6145 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 6177 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kExternRef: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 6149 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 6181 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kI32: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 11808 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kA8: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 199 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kAS8: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 743 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kA16: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 1223 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kAS16: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 1767 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kN8: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 195 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kNS8: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 739 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kAE: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 2247 } };

pub const TypeCanonicalizer_AddPredefinedTypes_kAF: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field_: 2759 } };

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_e_i: rt::Const<[CanonicalValueType; 2]> =
    rt::Const::new([TypeCanonicalizer_AddPredefinedTypes_kRefExtern, TypeCanonicalizer_AddPredefinedTypes_kI32]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_t_i: rt::Const<[CanonicalValueType; 2]> =
    rt::Const::new([TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern, TypeCanonicalizer_AddPredefinedTypes_kI32]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_e_rr: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_t_ss: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_e_rii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_t_sii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_ri: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_si: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_rr: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_ss: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_e_a16ii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kA16,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_t_as16ii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kAS16,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_ra16i: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kA16,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_sas16i: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kAS16,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_ra8i: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kA8,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_i_sas8i: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef,
    TypeCanonicalizer_AddPredefinedTypes_kAS8,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_n8_r: rt::Const<[CanonicalValueType; 2]> =
    rt::Const::new([TypeCanonicalizer_AddPredefinedTypes_kN8, TypeCanonicalizer_AddPredefinedTypes_kExternRef]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_ns8_s: rt::Const<[CanonicalValueType; 2]> =
    rt::Const::new([TypeCanonicalizer_AddPredefinedTypes_kNS8, TypeCanonicalizer_AddPredefinedTypes_kSharedExternRef]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_e_a8ii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kA8,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_t_as8ii: rt::Const<[CanonicalValueType; 4]> = rt::Const::new([
    TypeCanonicalizer_AddPredefinedTypes_kSharedRefExtern,
    TypeCanonicalizer_AddPredefinedTypes_kAS8,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
    TypeCanonicalizer_AddPredefinedTypes_kI32,
]);

pub static TypeCanonicalizer_AddPredefinedTypes_kReps_configureAll: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([
        TypeCanonicalizer_AddPredefinedTypes_kAE,
        TypeCanonicalizer_AddPredefinedTypes_kAF,
        TypeCanonicalizer_AddPredefinedTypes_kA8,
        TypeCanonicalizer_AddPredefinedTypes_kExternRef,
    ]);

pub static TypeCanonicalizer_AddPredefinedTypes_kPredefinedSigs: rt::Const<[tuple_76e5; 25]> = rt::Const::new([
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 6 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 7 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 8 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_rr.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 9 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_ss.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 10 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_rr.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 11 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_ss.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 12 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_rii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 13 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_sii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 14 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_ri.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 15 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_si.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 16 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_ri.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 17 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_si.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 18 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_rr.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 19 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 2 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_ss.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 20 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_a16ii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 21 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_as16ii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 22 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_ra16i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 23 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_sas16i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 24 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_ra8i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 25 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_i_sas8i.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 26 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_n8_r.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 27 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 1 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_ns8_s.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 28 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_e_a8ii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 29 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 1 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 3 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_t_as8ii.p() as *const CanonicalValueType,
            },
        },
    },
    tuple_76e5 {
        __base_: __tuple_impl_60de {
            base___tuple_leaf_0_CanonicalTypeIndex_0: __tuple_leaf_0_CanonicalTypeIndex_0 {
                __value_: CanonicalTypeIndex { base: TypeIndex { index: 30 } },
            },
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0 { __value_: 0 },
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0 { __value_: 4 },
            base___tuple_leaf_3_const_CanonicalValueType_ptr_0: __tuple_leaf_3_const_CanonicalValueType_ptr_0 {
                __value_: TypeCanonicalizer_AddPredefinedTypes_kReps_configureAll.p() as *const CanonicalValueType,
            },
        },
    },
]);

impl TypeCanonicalizer {
    pub unsafe fn IsCanonicalSubtype(
        this: *mut Self,
        sub_index: CanonicalTypeIndex,
        super_type: CanonicalValueType,
    ) -> bool {
        // Fast path without synchronization:
        if sub_index.op_eq(super_type.ref_index()) {
            return true;
        }
        // If the supertype is exact, then only the equality case above is
        // successful.
        if super_type.base.is_exact() {
            return false;
        }
        // Multiple threads could try to register and access recursive groups
        // concurrently.
        // TODO(manoskouk): Investigate if we can improve this synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::IsCanonicalSubtype_Locked(this, sub_index, super_type.ref_index())
    }

    pub unsafe fn IsCanonicalSubtype_Locked(
        this: *const Self,
        mut sub_index: CanonicalTypeIndex,
        super_index: CanonicalTypeIndex,
    ) -> bool {
        while sub_index.base.valid() {
            if sub_index.op_eq(super_index) {
                return true;
            }
            // TODO(jkummerow): Investigate if replacing this with
            // `sub_index = canonical_types_[sub_index].supertype;`
            // has acceptable performance, which would allow us to save the memory
            // cost of storing {canonical_supertypes_}.
            sub_index = *vector_CanonicalTypeIndex::op_index_const(
                &raw const (*this).canonical_supertypes_,
                sub_index.base.index as usize,
            );
        }
        false
    }

    pub unsafe fn IsHeapSubtype(this: *const Self, sub: CanonicalTypeIndex, super_: CanonicalTypeIndex) -> bool {
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        Self::IsCanonicalSubtype_Locked(this, sub, super_)
    }

    pub unsafe fn EmptyStorageForTesting(this: *mut Self) {
        let _cmp = CmpEQImpl_usize_i32(WasmEngine::NativeModuleCount(GetWasmEngine()), 0);
        rt::check!(_cmp, V8_Fatal, c"GetWasmEngine()->NativeModuleCount() == 0");
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        TypeCanonicalizer_CanonicalTypeVector::ClearForTesting(&raw mut (*this).canonical_types_);
        vector_CanonicalTypeIndex::clear(&raw mut (*this).canonical_supertypes_);
        unordered_set_CanonicalGroup_470c::clear(&raw mut (*this).canonical_groups_);
        unordered_set_29da::clear(&raw mut (*this).canonical_singleton_groups_);
        Zone::Reset(&raw mut (*this).zone_);
        Self::AddPredefinedTypes(this);
    }

    pub unsafe fn CanonicalizeTypeDef(
        this: *mut Self,
        module: *const WasmModule,
        recgroup_start: ModuleTypeIndex,
        canonical_recgroup_start: CanonicalTypeIndex,
        offset_in_recgroup: u32,
    ) -> TypeCanonicalizer_CanonicalType {
        let CanonicalizeTypeIndex =
            TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420 { recgroup_start, module, canonical_recgroup_start };
        let CanonicalizeValueType = TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438 { CanonicalizeTypeIndex };
        let module_type_index =
            ModuleTypeIndex { base: TypeIndex { index: recgroup_start.base.index.wrapping_add(offset_in_recgroup) } };
        let mut type_ = *WasmModule::type_(module, module_type_index);
        let supertype =
            TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420::call(&raw const CanonicalizeTypeIndex, type_.supertype);
        match type_.kind {
            TypeDefinition::kFunction => {
                let original_sig = type_.function_sig;
                let mut builder = CanonicalSig_Builder::new(
                    &raw mut (*this).zone_,
                    FunctionSig::return_count(original_sig),
                    FunctionSig::parameter_count(original_sig),
                );
                let range_1 = FunctionSig::returns(original_sig);
                for ret_ in rt::values(range_1.begin(), range_1.end()) {
                    SignatureBuilder_CanonicalSig_CanonicalValueType::AddReturn(
                        &raw mut builder.base,
                        TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438::call(&raw const CanonicalizeValueType, ret_),
                    );
                }
                let range_2 = FunctionSig::parameters(original_sig);
                for param in rt::values(range_2.begin(), range_2.end()) {
                    SignatureBuilder_CanonicalSig_CanonicalValueType::AddParam(
                        &raw mut builder.base,
                        TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438::call(&raw const CanonicalizeValueType, param),
                    );
                }
                let index = CanonicalTypeIndex {
                    base: TypeIndex { index: canonical_recgroup_start.base.index.wrapping_add(offset_in_recgroup) },
                };
                return TypeCanonicalizer_CanonicalType::new(
                    CanonicalSig_Builder::Get(&raw const builder, index),
                    supertype,
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::kStruct => {
                let original_type = *type_.struct_type();
                let mut builder = StructTypeBase_BuilderImpl_6254::new(
                    &raw mut (*this).zone_,
                    StructTypeBase::field_count(original_type as *const StructTypeBase),
                    StructTypeBase::is_descriptor(original_type as *const StructTypeBase),
                    StructTypeBase::is_shared(original_type as *const StructTypeBase),
                );
                let mut i: u32 = 0;
                while i < StructTypeBase::field_count(original_type as *const StructTypeBase) {
                    StructTypeBase_BuilderImpl_6254::AddField(
                        &raw mut builder,
                        TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438::call(
                            &raw const CanonicalizeValueType,
                            StructType::field(original_type, i),
                        ),
                        StructTypeBase::mutability(original_type as *const StructTypeBase, i),
                        StructTypeBase::field_offset(original_type as *const StructTypeBase, i),
                    );
                    i = i.wrapping_add(1);
                }
                StructTypeBase_BuilderImpl_6254::set_total_fields_size(
                    &raw mut builder,
                    StructTypeBase::total_fields_size(original_type as *const StructTypeBase),
                );
                return TypeCanonicalizer_CanonicalType::new_CanonicalStructType_ptr(
                    StructTypeBase_BuilderImpl_6254::Build(
                        &raw mut builder,
                        StructTypeBase_BuilderImpl_6254::kUseProvidedOffsets,
                    ),
                    supertype,
                    TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420::call(
                        &raw const CanonicalizeTypeIndex,
                        type_.descriptor,
                    ),
                    TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420::call(
                        &raw const CanonicalizeTypeIndex,
                        type_.describes,
                    ),
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::kArray => {
                let mut element_type = TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438::call(
                    &raw const CanonicalizeValueType,
                    (**type_.array_type()).element_type(),
                );
                let array_type = Zone::New_a339(
                    &raw mut (*this).zone_,
                    &raw mut element_type,
                    &mut (**type_.array_type()).base.mutability(),
                    &raw mut type_.is_shared,
                );
                return TypeCanonicalizer_CanonicalType::new_CanonicalArrayType_ptr(
                    array_type,
                    supertype,
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::kCont => {
                let mut canonical_index = TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420::call(
                    &raw const CanonicalizeTypeIndex,
                    (**type_.cont_type()).contfun_typeindex(),
                );
                let canonical_cont = Zone::New_d71b(&raw mut (*this).zone_, &raw mut canonical_index);
                return TypeCanonicalizer_CanonicalType::new_CanonicalContType_ptr(
                    canonical_cont,
                    supertype,
                    type_.is_final,
                    type_.is_shared,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420 {
    pub recgroup_start: ModuleTypeIndex,
    pub module: *const WasmModule,
    pub canonical_recgroup_start: CanonicalTypeIndex,
}

impl TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_index: ModuleTypeIndex) -> CanonicalTypeIndex {
        if !type_index.base.valid() {
            return CanonicalTypeIndex::Invalid();
        }
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            type_index.op_cmp((*this).recgroup_start),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            // This references a type from an earlier recgroup; use the
            // already-canonicalized type index.
            return WasmModule::canonical_type_id((*this).module, type_index);
        }
        // For types within the same recgroup, generate indexes assuming that this
        // is a new canonical recgroup. To prevent truncation in the
        // CanonicalValueType's bit field, we must check the range here.
        let new_index: u32 = (*this)
            .canonical_recgroup_start
            .base
            .index
            .wrapping_add(type_index.base.index.wrapping_sub((*this).recgroup_start.base.index));
        if new_index as usize >= kMaxCanonicalTypes {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        CanonicalTypeIndex { base: TypeIndex { index: new_index } }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438 {
    pub CanonicalizeTypeIndex: TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420,
}

impl TypeCanonicalizer_CanonicalizeTypeDef_Lambda_438 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: ValueType) -> CanonicalValueType {
        if !type_.base.has_index() {
            return CanonicalValueType { base: type_.base };
        }
        type_.Canonicalize(TypeCanonicalizer_CanonicalizeTypeDef_Lambda_420::call(
            &raw const (*this).CanonicalizeTypeIndex,
            type_.ref_index(),
        ))
    }
}

impl TypeCanonicalizer {
    // Returns the index of the canonical representative of the first type in this
    // group if it exists, and `CanonicalTypeIndex::Invalid()` otherwise.
    pub unsafe fn FindCanonicalGroup(
        this: *const Self,
        group: *const TypeCanonicalizer_CanonicalGroup,
    ) -> CanonicalTypeIndex {
        let it = unordered_set_CanonicalGroup_470c::find(&raw const (*this).canonical_groups_, group);
        if op_eq___hash_const_iterator_0783_ref(
            it,
            unordered_set_CanonicalGroup_470c::end(&raw const (*this).canonical_groups_),
        ) {
            CanonicalTypeIndex::Invalid()
        } else {
            (*it.op_arrow()).first
        }
    }

    // Returns the canonical index of the given group if it already exists.
    pub unsafe fn FindCanonicalGroup_CanonicalSingletonGroup_ref(
        this: *const Self,
        group: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> CanonicalTypeIndex {
        let it = unordered_set_29da::find(&raw const (*this).canonical_singleton_groups_, group);
        if op_eq___hash_const_iterator_fe00_ref(
            it,
            unordered_set_29da::end(&raw const (*this).canonical_singleton_groups_),
        ) {
            CanonicalTypeIndex::Invalid()
        } else {
            (*it.op_arrow()).index
        }
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        // The storage of the canonical group's types is accounted for via the
        // allocator below (which tracks the zone memory).
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut result = ContentSize_CanonicalTypeIndex(&raw const (*this).canonical_supertypes_);
        result = result.wrapping_add(ContentSize_CanonicalGroup_2440(&raw const (*this).canonical_groups_));
        result = result.wrapping_add(ContentSize_3a1d(&raw const (*this).canonical_singleton_groups_));
        // Note: the allocator also tracks zone allocations of `canonical_types_`.
        result = result.wrapping_add(AccountingAllocator::GetCurrentMemoryUsage(&raw const (*this).allocator_));
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"TypeCanonicalizer: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    pub unsafe fn GetCurrentNumberOfTypes(this: *const Self) -> usize {
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        vector_CanonicalTypeIndex::size(&raw const (*this).canonical_supertypes_)
    }
}

pub unsafe fn MaybeGrowRtts(
    isolate: *mut Isolate,
    mut old_rtts_raw: Tagged_WeakFixedArray,
    id: CanonicalTypeIndex,
    allocation: AllocationType,
) -> MaybeDirectHandle_WeakFixedArray {
    // This invocation's {id} may be the next invocation's {old_length}, and
    // the {old_length * 3} computation below must not overflow.
    // Canonical types are zero-indexed.
    let length: u32 = id.base.index.wrapping_add(1);
    // Fast path: length is sufficient.
    let old_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*old_rtts_raw.op_arrow()).base.base,
    ));
    if old_length >= length {
        return MaybeDirectHandle_WeakFixedArray::new();
    }
    // Allocate a bigger WeakFixedArray, growing exponentially.
    let new_length: u32 = (old_length.wrapping_mul(3) / 2).max(length);
    let _cmp = CmpLTImpl_u32_u32(old_length, new_length);
    rt::check!(_cmp, V8_Fatal, c"old_length < new_length");
    // Allocation can invalidate previous unhandled pointers.
    let old_rtts = DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(old_rtts_raw, isolate);
    old_rtts_raw = Tagged_WeakFixedArray::new();
    // We allocate the WeakFixedArray filled with undefined values, as we cannot
    // pass the cleared value in a handle (see https://crbug.com/364591622). We
    // overwrite the new entries via {MemsetTagged} afterwards.
    let new_rtts = DirectHandle_WeakFixedArray::new_WeakFixedArray(WeakFixedArray::New_Isolate(
        isolate,
        new_length,
        allocation,
        MaybeDirectHandle_Object::new(),
    ));
    TaggedArrayBase_WeakFixedArray_MaybeObject::CopyElements(
        isolate,
        new_rtts.op_deref(),
        0,
        old_rtts.op_deref(),
        0,
        old_length,
        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
    );
    MemsetTagged_CompressedMaybeObjectSlot(
        TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfFirstElement(
            new_rtts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject
        )
        .base
        .op_add(old_length)
        .base,
        Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
        new_length.wrapping_sub(old_length) as usize,
    );
    MaybeDirectHandle_WeakFixedArray::new_WeakFixedArray(new_rtts)
}

impl TypeCanonicalizer {
    // static
    pub unsafe fn PrepareForCanonicalTypeId(isolate: *mut Isolate, id: CanonicalTypeIndex, shared: SharedFlag) {
        let mut new_rtts = DirectHandle_WeakFixedArray::new();
        if MaybeGrowRtts(isolate, Heap::wasm_canonical_rtts(Isolate::heap(isolate)), id, allocation_type::kOld)
            .ToHandle_WeakFixedArray(&raw mut new_rtts)
        {
            Heap::SetWasmCanonicalRtts(Isolate::heap(isolate), new_rtts.op_deref());
        }
        if *SharedFlag::to_bool_ref(&raw const shared) {
            // Another thread may cause shared GC while holding this mutex. We have to
            // use a safepoint-aware MutexGuard here, otherwise the GC might wait
            // forever on this blocked thread.
            let mut mutex_guard = rt::room!(ParkedMutexGuard);
            ParkedMutexGuard::ctor_LocalIsolate_ptr(
                &raw mut mutex_guard,
                Isolate::main_thread_local_isolate(isolate),
                Isolate::wasm_shared_canonical_types_mutex(Isolate::shared_space_isolate(isolate)),
            );
            let _mutex_guard = rt::guard(&raw mut mutex_guard);
            let mut new_shared_rtts = DirectHandle_WeakFixedArray::new();
            if MaybeGrowRtts(
                isolate,
                Heap::wasm_shared_canonical_rtts(Isolate::heap(Isolate::shared_space_isolate(isolate))),
                id,
                allocation_type::kSharedOld,
            )
            .ToHandle_WeakFixedArray(&raw mut new_shared_rtts)
            {
                Heap::SetWasmSharedCanonicalRtts(
                    Isolate::heap(Isolate::shared_space_isolate(isolate)),
                    new_shared_rtts.op_deref(),
                );
            }
        }
    }

    // static
    pub unsafe fn ClearWasmCanonicalTypesForTesting(isolate: *mut Isolate) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Heap::SetWasmCanonicalRtts(
            Isolate::heap(isolate),
            Tagged_WeakFixedArray::new_ReadOnly_WeakFixedArray(roots.empty_weak_fixed_array()),
        );
        Heap::SetJSToWasmWrappers(
            Isolate::heap(isolate),
            Heap::empty_protected_weak_fixed_array(Isolate::heap(isolate)),
        );
    }

    pub unsafe fn IsShared(this: *const Self, index: CanonicalTypeIndex) -> SharedFlag {
        (*TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index)).is_shared
    }

    pub unsafe fn has_descriptor(this: *const Self, index: CanonicalTypeIndex) -> bool {
        (*TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index))
            .descriptor
            .base
            .valid()
    }

    pub unsafe fn is_descriptor(this: *const Self, index: CanonicalTypeIndex) -> bool {
        (*TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index))
            .describes
            .base
            .valid()
    }
}

// We use ValueType instances constructed from canonical type indices, so we
// can't let them get bigger than what we have storage space for.
// We can raise this limit as long as we have unused bits in the ValueType.
pub const kMaxCanonicalTypes: usize = 2 * kV8MaxWasmTypes;

// A singleton class, responsible for isorecursive canonicalization of wasm
// types.
// A recursive group is a subsequence of types explicitly marked in the type
// section of a wasm module. Identical recursive groups have to be canonicalized
// to a single canonical group. Respective types in two identical groups are
// considered identical for all purposes.
// Two groups are considered identical if they have the same shape, and all
// type indices referenced in the same position in both groups reference:
// - identical types, if those do not belong to the rec. group,
// - types in the same relative position in the group, if those belong to the
//   rec. group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer {
    pub canonical_supertypes_: vector_CanonicalTypeIndex,
    // Set of all known canonical recgroups of size >=2.
    pub canonical_groups_: unordered_set_CanonicalGroup_470c,
    // Set of all known canonical recgroups of size 1.
    pub canonical_singleton_groups_: unordered_set_29da,
    // Maps canonical indices back to the types.
    pub canonical_types_: TypeCanonicalizer_CanonicalTypeVector,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub mutex_: Mutex,
}

impl TypeCanonicalizer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        unordered_set_29da::dtor(&raw mut (*this).canonical_singleton_groups_);
        unordered_set_CanonicalGroup_470c::dtor(&raw mut (*this).canonical_groups_);
        vector_CanonicalTypeIndex::dtor(&raw mut (*this).canonical_supertypes_);
    }

    pub const kPredefinedArrayI8Index: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 0 } };
}

pub static TypeCanonicalizer_kPredefinedArrayI8Index_: rt::Const<CanonicalTypeIndex> =
    rt::Const::new(TypeCanonicalizer::kPredefinedArrayI8Index);

impl TypeCanonicalizer {
    pub const kPredefinedArrayI8SharedIndex: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 1 } };

    pub const kPredefinedArrayI16Index: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 2 } };
}

pub static TypeCanonicalizer_kPredefinedArrayI16Index_: rt::Const<CanonicalTypeIndex> =
    rt::Const::new(TypeCanonicalizer::kPredefinedArrayI16Index);

impl TypeCanonicalizer {
    pub const kPredefinedArrayI16SharedIndex: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 3 } };

    pub const kPredefinedArrayExternRefIndex: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 4 } };

    pub const kPredefinedArrayFuncRefIndex: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 5 } };

    // Function signatures for compile-time builtins.
    // Shorthands: "r" = nullable "externref", "e" = non-nullable "ref extern",
    // "s" = "(ref shared null extern)", "t" = "(ref shared extern)".
    pub const kPredefinedSigIndex_e_i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 6 } };

    pub const kPredefinedSigIndex_t_i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 7 } };

    pub const kPredefinedSigIndex_e_r: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 8 } };

    pub const kPredefinedSigIndex_t_s: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 9 } };

    pub const kPredefinedSigIndex_e_rr: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 10 } };

    pub const kPredefinedSigIndex_t_ss: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 11 } };

    pub const kPredefinedSigIndex_e_rii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 12 } };

    pub const kPredefinedSigIndex_t_sii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 13 } };

    pub const kPredefinedSigIndex_i_r: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 14 } };

    pub const kPredefinedSigIndex_i_s: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 15 } };

    pub const kPredefinedSigIndex_i_ri: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 16 } };

    pub const kPredefinedSigIndex_i_si: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 17 } };

    pub const kPredefinedSigIndex_i_rr: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 18 } };

    pub const kPredefinedSigIndex_i_ss: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 19 } };

    // Shorthands: "a16" = nullable array of i16, "a8" analogous,
    // "as16" = shared nullable array of i16, "as8" analogous,
    // "n8" = non-nullable array of i8, "ns8" = non-nullable shared array of i8.
    pub const kPredefinedSigIndex_e_a16ii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 20 } };

    pub const kPredefinedSigIndex_t_as16ii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 21 } };

    pub const kPredefinedSigIndex_i_ra16i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 22 } };

    pub const kPredefinedSigIndex_i_sas16i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 23 } };

    pub const kPredefinedSigIndex_i_ra8i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 24 } };

    pub const kPredefinedSigIndex_i_sas8i: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 25 } };

    pub const kPredefinedSigIndex_n8_r: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 26 } };

    pub const kPredefinedSigIndex_ns8_s: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 27 } };

    pub const kPredefinedSigIndex_e_a8ii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 28 } };

    pub const kPredefinedSigIndex_t_as8ii: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 29 } };

    pub const kPredefinedSigIndex_configureAll: CanonicalTypeIndex =
        CanonicalTypeIndex { base: TypeIndex { index: 30 } };

    pub const kNumberOfPredefinedTypes: u32 = 31;

    // TODO(manoskouk): Implement a fast version of this if we have evidence that
    // it is needed.
    #[inline]
    pub unsafe fn GetSubtypingDepth_Slow(this: *const Self, index: CanonicalTypeIndex) -> u8 {
        let mut depth: u8 = 0;
        let mut type_ = TypeCanonicalizer_CanonicalTypeVector::op_index(&raw const (*this).canonical_types_, index);
        while (*type_).supertype.base.valid() {
            type_ = TypeCanonicalizer_CanonicalTypeVector::op_index(
                &raw const (*this).canonical_types_,
                (*type_).supertype,
            );
            depth = depth.wrapping_add(1);
        }
        depth
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalType {
    pub function_sig: *const CanonicalSig,
    pub supertype: CanonicalTypeIndex,
    pub descriptor: CanonicalTypeIndex,
    pub describes: CanonicalTypeIndex,
    pub kind: TypeCanonicalizer_CanonicalType_Kind,
    pub is_final: bool,
    pub is_shared: SharedFlag,
}

impl TypeCanonicalizer_CanonicalType {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const CanonicalStructType {
        &raw const *self as *mut *const CanonicalStructType
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const CanonicalArrayType {
        &raw const *self as *mut *const CanonicalArrayType
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const CanonicalContType {
        &raw const *self as *mut *const CanonicalContType
    }
}

impl TypeCanonicalizer_CanonicalType {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut TypeCanonicalizer_CanonicalType_Union) = *(p1 as *mut TypeCanonicalizer_CanonicalType_Union);
        (*this).supertype = (*p1).supertype;
        (*this).descriptor = (*p1).descriptor;
        (*this).describes = (*p1).describes;
        (*this).kind = (*p1).kind;
        (*this).is_final = (*p1).is_final;
        (*this).is_shared = (*p1).is_shared;
        this
    }
}

pub type TypeCanonicalizer_CanonicalType_Kind = i8;
impl TypeCanonicalizer_CanonicalType {
    pub const kFunction: TypeCanonicalizer_CanonicalType_Kind = 0;
    pub const kStruct: TypeCanonicalizer_CanonicalType_Kind = 1;
    pub const kArray: TypeCanonicalizer_CanonicalType_Kind = 2;
    pub const kCont: TypeCanonicalizer_CanonicalType_Kind = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalType_Union {
    pub function_sig: *const CanonicalSig,
}

impl TypeCanonicalizer_CanonicalType_Union {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const CanonicalStructType {
        &raw const *self as *mut *const CanonicalStructType
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const CanonicalArrayType {
        &raw const *self as *mut *const CanonicalArrayType
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const CanonicalContType {
        &raw const *self as *mut *const CanonicalContType
    }
}

impl TypeCanonicalizer_CanonicalType {
    #[inline]
    pub unsafe fn new(
        sig: *const CanonicalSig,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            function_sig: sig,
            supertype,
            descriptor: CanonicalTypeIndex { base: kNoType.base },
            describes: CanonicalTypeIndex { base: kNoType.base },
            kind: Self::kFunction,
            is_final,
            is_shared,
        }
    }

    #[inline]
    pub unsafe fn new_CanonicalStructType_ptr(
        type_: *const CanonicalStructType,
        supertype: CanonicalTypeIndex,
        descriptor: CanonicalTypeIndex,
        describes: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor,
            describes,
            kind: Self::kStruct,
            is_final,
            is_shared,
        };
        *this.struct_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new_CanonicalArrayType_ptr(
        type_: *const CanonicalArrayType,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor: CanonicalTypeIndex { base: kNoType.base },
            describes: CanonicalTypeIndex { base: kNoType.base },
            kind: Self::kArray,
            is_final,
            is_shared,
        };
        *this.array_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new_CanonicalContType_ptr(
        type_: *const CanonicalContType,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor: CanonicalTypeIndex { base: kNoType.base },
            describes: CanonicalTypeIndex { base: kNoType.base },
            kind: Self::kCont,
            is_final,
            is_shared,
        };
        *this.cont_type() = type_;
        this
    }
}

// Define the range of a recursion group; for use in {CanonicalHashing} and
// {CanonicalEquality}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_RecursionGroupRange {
    pub first: CanonicalTypeIndex,
    pub last: CanonicalTypeIndex,
}

impl TypeCanonicalizer_RecursionGroupRange {
    #[inline]
    pub unsafe fn Contains(self, index: CanonicalTypeIndex) -> bool {
        IsInRange_u32_u32(index.base.index, self.first.base.index, self.last.base.index)
    }
}

// Support for hashing of recursion groups, where type indexes have to be
// hashed relative to the recursion group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalHashing {
    pub hasher: Hasher,
    pub recgroup: TypeCanonicalizer_RecursionGroupRange,
}

impl TypeCanonicalizer_CanonicalHashing {
    #[inline]
    pub unsafe fn new(recgroup: TypeCanonicalizer_RecursionGroupRange) -> Self {
        Self { hasher: Hasher::new(), recgroup }
    }

    #[inline]
    pub unsafe fn MakeGroupRelative(this: *mut Self, index: CanonicalTypeIndex) -> u32 {
        let is_relative = if (*this).recgroup.Contains(index) { 1i32 } else { 0i32 } as u32;
        let relative: u32 = index.base.index.wrapping_sub(is_relative.wrapping_mul((*this).recgroup.first.base.index));
        (relative << 1) | is_relative
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mut type_: TypeCanonicalizer_CanonicalType) {
        // Add several pieces of information in a single number, for faster
        // hashing.
        let supertype_index = Self::MakeGroupRelative(this, type_.supertype);
        let metadata: u32 = (supertype_index << 2)
            | ((*SharedFlag::base_value_a8cdf(&raw mut type_.is_shared) as i32) << 1) as u32
            | type_.is_final as u32;
        Hasher::Add_u32(&raw mut (*this).hasher, metadata);
        match type_.kind {
            TypeCanonicalizer_CanonicalType::kFunction => {
                Self::Add_CanonicalSig_ref(this, type_.function_sig);
            }
            TypeCanonicalizer_CanonicalType::kStruct => {
                let descriptor_index = Self::MakeGroupRelative(this, type_.descriptor);
                let describes_index = Self::MakeGroupRelative(this, type_.describes);
                // {MakeGroupRelative} returns a value at most 1 bit bigger than
                // the max canonical index, which currently fits into 20 bits. So
                // by shifting left by 11, we're not truncating anything. (And even
                // if we did, it's just a hash, collisions are OK.)
                let desc: u32 = (descriptor_index << 11) ^ describes_index;
                Hasher::Add_u32(&raw mut (*this).hasher, desc);
                Self::Add_CanonicalStructType_ref(this, *type_.struct_type());
            }
            TypeCanonicalizer_CanonicalType::kArray => {
                Self::Add_CanonicalArrayType_ref(this, *type_.array_type());
            }
            TypeCanonicalizer_CanonicalType::kCont => {
                Self::Add_CanonicalContType_ref(this, **type_.cont_type());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn Add_CanonicalValueType(this: *mut Self, value_type: CanonicalValueType) {
        if value_type.base.has_index() && (*this).recgroup.Contains(value_type.ref_index()) {
            // For relative indexed types, add the relative index and the other bits
            // separately.
            // Shift the relative index by {kMaxCanonicalTypes} to map it to a
            // different index space (note that collisions in hashing are OK
            // though).
            Hasher::Add_u32(&raw mut (*this).hasher, value_type.all_bits_without_index());
            Hasher::Add_usize(
                &raw mut (*this).hasher,
                (value_type.ref_index().base.index.wrapping_sub((*this).recgroup.first.base.index) as usize)
                    .wrapping_add(kMaxCanonicalTypes),
            );
        } else {
            Hasher::Add_CanonicalValueType(&raw mut (*this).hasher, value_type);
        }
    }

    #[inline]
    pub unsafe fn Add_CanonicalSig_ref(this: *mut Self, sig: *const CanonicalSig) {
        Hasher::Add_usize(
            &raw mut (*this).hasher,
            Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType),
        );
        let range_1 = Signature_CanonicalValueType::all(sig as *const Signature_CanonicalValueType);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            Self::Add_CanonicalValueType(this, type_);
        }
    }

    #[inline]
    pub unsafe fn Add_CanonicalStructType_ref(this: *mut Self, struct_type: *const CanonicalStructType) {
        Hasher::AddRange_iterator_range_const_bool_ptr(
            &raw mut (*this).hasher,
            StructTypeBase::mutabilities(struct_type as *const StructTypeBase),
        );
        let range_1 = CanonicalStructType::fields(struct_type);
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let field: *const ValueTypeBase = at_1 as *const ValueTypeBase;
            Self::Add_CanonicalValueType(this, CanonicalValueType { base: *field });
        }
    }

    #[inline]
    pub unsafe fn Add_CanonicalArrayType_ref(this: *mut Self, array_type: *const CanonicalArrayType) {
        Hasher::Add_bool(&raw mut (*this).hasher, (*array_type).base.mutability());
        Self::Add_CanonicalValueType(this, (*array_type).element_type());
    }

    #[inline]
    pub unsafe fn Add_CanonicalContType_ref(this: *mut Self, cont_type: CanonicalContType) {
        let cont_index: CanonicalTypeIndex = cont_type.contfun_typeindex();
        if (*this).recgroup.Contains(cont_index) {
            Hasher::Add_usize(
                &raw mut (*this).hasher,
                (cont_index.base.index.wrapping_sub((*this).recgroup.first.base.index) as usize)
                    .wrapping_add(kMaxCanonicalTypes),
            );
        } else {
            Hasher::Add_u32(&raw mut (*this).hasher, cont_index.base.index);
        }
    }

    #[inline]
    pub unsafe fn hash(self) -> usize {
        if (*v8_flags.p()).hashes_collide.to_bool() {
            return kCollidingHash as usize;
        }
        let h: usize = self.hasher.hash();
        h
    }
}

// Support for equality checking of recursion groups, where type indexes have
// to be compared relative to their respective recursion group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalEquality {
    // Recursion group bounds for LHS and RHS.
    pub recgroup1: TypeCanonicalizer_RecursionGroupRange,
    pub recgroup2: TypeCanonicalizer_RecursionGroupRange,
}

impl TypeCanonicalizer_CanonicalEquality {
    #[inline]
    pub unsafe fn new(
        recgroup1: TypeCanonicalizer_RecursionGroupRange,
        recgroup2: TypeCanonicalizer_RecursionGroupRange,
    ) -> Self {
        Self { recgroup1, recgroup2 }
    }

    #[inline]
    pub unsafe fn EqualTypeIndex(self, index1: CanonicalTypeIndex, index2: CanonicalTypeIndex) -> bool {
        let relative_index: bool = self.recgroup1.Contains(index1);
        if relative_index != self.recgroup2.Contains(index2) {
            return false;
        }
        if relative_index {
            // Compare relative type indexes within the respective recgroups.
            let rel_type1: u32 = index1.base.index.wrapping_sub(self.recgroup1.first.base.index);
            let rel_type2: u32 = index2.base.index.wrapping_sub(self.recgroup2.first.base.index);
            if rel_type1 != rel_type2 {
                return false;
            }
        } else if !index1.op_eq(index2) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn EqualType(
        this: *const Self,
        type1: *const TypeCanonicalizer_CanonicalType,
        type2: *const TypeCanonicalizer_CanonicalType,
    ) -> bool {
        if !(*this).EqualTypeIndex((*type1).supertype, (*type2).supertype) {
            return false;
        }
        if (*type1).is_final != (*type2).is_final {
            return false;
        }
        if !op_eq_SharedFlag_ref((*type1).is_shared, (*type2).is_shared) {
            return false;
        }
        match (*type1).kind {
            TypeCanonicalizer_CanonicalType::kFunction => {
                return (*type2).kind == TypeCanonicalizer_CanonicalType::kFunction
                    && Self::EqualSig(this, (*type1).function_sig, (*type2).function_sig);
            }
            TypeCanonicalizer_CanonicalType::kStruct => {
                return (*type2).kind == TypeCanonicalizer_CanonicalType::kStruct
                    && (*this).EqualTypeIndex((*type1).descriptor, (*type2).descriptor)
                    && (*this).EqualTypeIndex((*type1).describes, (*type2).describes)
                    && Self::EqualStructType(this, *(*type1).struct_type(), *(*type2).struct_type());
            }
            TypeCanonicalizer_CanonicalType::kArray => {
                return (*type2).kind == TypeCanonicalizer_CanonicalType::kArray
                    && (*this).EqualArrayType(**(*type1).array_type(), **(*type2).array_type());
            }
            TypeCanonicalizer_CanonicalType::kCont => {
                return (*type2).kind == TypeCanonicalizer_CanonicalType::kCont
                    && (*this).EqualContType(**(*type1).cont_type(), **(*type2).cont_type());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn EqualTypes(
        this: *const Self,
        types1: Vector_const_CanonicalType,
        types2: Vector_const_CanonicalType,
    ) -> bool {
        equal_42e3(
            types1.begin(),
            types1.end(),
            types2.begin(),
            types2.end(),
            bind_front_member_5c18(
                &mut rt::MemberFn::new(
                    Self::EqualType
                        as unsafe fn(
                            *const Self,
                            *const TypeCanonicalizer_CanonicalType,
                            *const TypeCanonicalizer_CanonicalType,
                        ) -> bool,
                ),
                this,
            ),
        )
    }

    #[inline]
    pub unsafe fn EqualValueType(self, type1: CanonicalValueType, type2: CanonicalValueType) -> bool {
        let indexed: bool = type1.base.has_index();
        if indexed != type2.base.has_index() {
            return false;
        }
        if indexed {
            return type1.is_equal_except_index(type2) && self.EqualTypeIndex(type1.ref_index(), type2.ref_index());
        }
        type1.op_eq(type2)
    }

    pub unsafe fn EqualValueType_by_pointer(p0: *const Self, p1: u32, p2: u32) -> bool {
        Self::EqualValueType(*p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn EqualSig(this: *const Self, sig1: *const CanonicalSig, sig2: *const CanonicalSig) -> bool {
        if Signature_CanonicalValueType::parameter_count(sig1 as *const Signature_CanonicalValueType)
            != Signature_CanonicalValueType::parameter_count(sig2 as *const Signature_CanonicalValueType)
        {
            return false;
        }
        equal_5cc3(
            Signature_CanonicalValueType::all(sig1 as *const Signature_CanonicalValueType).begin(),
            Signature_CanonicalValueType::all(sig1 as *const Signature_CanonicalValueType).end(),
            Signature_CanonicalValueType::all(sig2 as *const Signature_CanonicalValueType).begin(),
            Signature_CanonicalValueType::all(sig2 as *const Signature_CanonicalValueType).end(),
            bind_front_member_bf5a(
                &mut rt::MemberFn::new(Self::EqualValueType_by_pointer as unsafe fn(*const Self, u32, u32) -> bool),
                this,
            ),
        )
    }

    #[inline]
    pub unsafe fn EqualStructType(
        this: *const Self,
        type1: *const CanonicalStructType,
        type2: *const CanonicalStructType,
    ) -> bool {
        equal_5cc3(
            CanonicalStructType::fields(type1).begin(),
            CanonicalStructType::fields(type1).end(),
            CanonicalStructType::fields(type2).begin(),
            CanonicalStructType::fields(type2).end(),
            bind_front_member_bf5a(
                &mut rt::MemberFn::new(Self::EqualValueType_by_pointer as unsafe fn(*const Self, u32, u32) -> bool),
                this,
            ),
        ) && equal_const_bool_ptr_const_bool_ptr(
            StructTypeBase::mutabilities(type1 as *const StructTypeBase).begin(),
            StructTypeBase::mutabilities(type1 as *const StructTypeBase).end(),
            StructTypeBase::mutabilities(type2 as *const StructTypeBase).begin(),
        )
    }

    #[inline]
    pub unsafe fn EqualArrayType(self, type1: CanonicalArrayType, type2: CanonicalArrayType) -> bool {
        type1.base.mutability() == type2.base.mutability()
            && self.EqualValueType(type1.element_type(), type2.element_type())
    }

    #[inline]
    pub unsafe fn EqualContType(self, type1: CanonicalContType, type2: CanonicalContType) -> bool {
        self.EqualTypeIndex(type1.contfun_typeindex(), type2.contfun_typeindex())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalGroup {
    // The storage of this vector is the TypeCanonicalizer's zone_.
    pub types: Vector_CanonicalType,
    pub first: CanonicalTypeIndex,
}

impl TypeCanonicalizer_CanonicalGroup {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, size: usize, first: CanonicalTypeIndex) -> Self {
        Self { types: Zone::AllocateVector_CanonicalType_e8b8(zone, size), first }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        let last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*this).first.base.index.wrapping_add((*this).types.size().wrapping_sub(1) as u32),
            },
        };
        let other_last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*other).first.base.index.wrapping_add((*other).types.size().wrapping_sub(1) as u32),
            },
        };
        let equality = TypeCanonicalizer_CanonicalEquality::new(
            TypeCanonicalizer_RecursionGroupRange { first: (*this).first, last },
            TypeCanonicalizer_RecursionGroupRange { first: (*other).first, last: other_last },
        );
        TypeCanonicalizer_CanonicalEquality::EqualTypes(
            &raw const equality,
            (*this).types.to_Vector_const_CanonicalType_CanonicalType(),
            (*other).types.to_Vector_const_CanonicalType_CanonicalType(),
        )
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize {
        let last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*this).first.base.index.wrapping_add((*this).types.size() as u32).wrapping_sub(1),
            },
        };
        let mut hasher = TypeCanonicalizer_CanonicalHashing::new(TypeCanonicalizer_RecursionGroupRange {
            first: (*this).first,
            last,
        });
        for t in rt::values((*this).types.begin(), (*this).types.end()) {
            TypeCanonicalizer_CanonicalHashing::Add(&raw mut hasher, t);
        }
        hasher.hash()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalSingletonGroup {
    pub type_: TypeCanonicalizer_CanonicalType,
    pub index: CanonicalTypeIndex,
}

impl TypeCanonicalizer_CanonicalSingletonGroup {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        let equality = TypeCanonicalizer_CanonicalEquality::new(
            TypeCanonicalizer_RecursionGroupRange { first: (*this).index, last: (*this).index },
            TypeCanonicalizer_RecursionGroupRange { first: (*other).index, last: (*other).index },
        );
        TypeCanonicalizer_CanonicalEquality::EqualType(
            &raw const equality,
            &raw const (*this).type_,
            &raw const (*other).type_,
        )
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize {
        let mut hasher = TypeCanonicalizer_CanonicalHashing::new(TypeCanonicalizer_RecursionGroupRange {
            first: (*this).index,
            last: (*this).index,
        });
        TypeCanonicalizer_CanonicalHashing::Add(&raw mut hasher, (*this).type_);
        hasher.hash()
    }
}

// Conceptually a vector of CanonicalType. Modification generally requires
// synchronization, read-only access can be done without locking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalTypeVector {
    pub segments_: [atomic_Segment_ptr; 977],
}

impl TypeCanonicalizer_CanonicalTypeVector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).segments_ as *mut atomic_Segment_ptr, 977usize, |e_1| {
            *e_1 = atomic_Segment_ptr::new()
        });
    }

    pub const kSegmentSize: u32 = 2048;

    pub const kNumSegments: u32 =
        ((kMaxCanonicalTypes + Self::kSegmentSize as usize - 1) / Self::kSegmentSize as usize) as u32;

    #[inline]
    pub unsafe fn op_index(this: *const Self, index: CanonicalTypeIndex) -> *const TypeCanonicalizer_CanonicalType {
        let segment_idx: u32 = index.base.index / Self::kSegmentSize;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpGTImpl_u32_u32(Self::kNumSegments, segment_idx);
        rt::check!(_cmp, V8_Fatal, c"kNumSegments > segment_idx");
        let segment = __atomic_base_Segment_ptr_0::load(
            (&raw const (*this).segments_ as *const atomic_Segment_ptr).offset(segment_idx as isize)
                as *const __atomic_base_Segment_ptr_0,
            memory_order_relaxed,
        );
        let type_ =
            TypeCanonicalizer_CanonicalTypeVector_Segment::op_index(segment, index.base.index % Self::kSegmentSize);
        type_
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, size: u32, zone: *mut Zone) {
        let mut segment_idx: u32 = size / Self::kSegmentSize;
        // Stop on the first segment (iterating backwards) which already exists.
        while __atomic_base_Segment_ptr_0::load(
            (&raw mut (*this).segments_ as *mut atomic_Segment_ptr).offset(segment_idx as isize)
                as *const __atomic_base_Segment_ptr_0,
            memory_order_relaxed,
        )
        .is_null()
        {
            __atomic_base_Segment_ptr_0::store(
                (&raw mut (*this).segments_ as *mut atomic_Segment_ptr).offset(segment_idx as isize)
                    as *mut __atomic_base_Segment_ptr_0,
                Zone::internal_New_Segment_102_ab214(zone),
                memory_order_relaxed,
            );
            let is_1 = segment_idx == 0;
            segment_idx = segment_idx.wrapping_sub(1);
            if is_1 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: CanonicalTypeIndex, type_: *const TypeCanonicalizer_CanonicalType) {
        // No checking needed, this is only executed after CheckMaxCanonicalIndex.
        let segment_idx: u32 = index.base.index / Self::kSegmentSize;
        let segment = __atomic_base_Segment_ptr_0::load(
            (&raw mut (*this).segments_ as *mut atomic_Segment_ptr).offset(segment_idx as isize)
                as *const __atomic_base_Segment_ptr_0,
            memory_order_relaxed,
        );
        TypeCanonicalizer_CanonicalTypeVector_Segment::set(segment, index.base.index % Self::kSegmentSize, type_);
    }

    #[inline]
    pub unsafe fn ClearForTesting(this: *mut Self) {
        for i in 0..Self::kNumSegments {
            if __atomic_base_Segment_ptr_0::load(
                (&raw mut (*this).segments_ as *mut atomic_Segment_ptr).offset(i as isize)
                    as *const __atomic_base_Segment_ptr_0,
                memory_order_relaxed,
            )
            .is_null()
            {
                break;
            }
            __atomic_base_Segment_ptr_0::store(
                (&raw mut (*this).segments_ as *mut atomic_Segment_ptr).offset(i as isize)
                    as *mut __atomic_base_Segment_ptr_0,
                std::ptr::null_mut::<TypeCanonicalizer_CanonicalTypeVector_Segment>(),
                memory_order_relaxed,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer_CanonicalTypeVector_Segment {
    pub content_: [atomic_const_CanonicalType_ptr; 2048],
}

impl TypeCanonicalizer_CanonicalTypeVector_Segment {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).content_ as *mut atomic_const_CanonicalType_ptr, 2048usize, |e_1| {
            *e_1 = atomic_const_CanonicalType_ptr::new()
        });
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, index: u32) -> *const TypeCanonicalizer_CanonicalType {
        __atomic_base_const_CanonicalType_ptr_0::load(
            (&raw const (*this).content_ as *const atomic_const_CanonicalType_ptr).offset(index as isize)
                as *const __atomic_base_const_CanonicalType_ptr_0,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, type_: *const TypeCanonicalizer_CanonicalType) {
        __atomic_base_const_CanonicalType_ptr_0::store(
            (&raw mut (*this).content_ as *mut atomic_const_CanonicalType_ptr).offset(index as isize)
                as *mut __atomic_base_const_CanonicalType_ptr_0,
            type_,
            memory_order_relaxed,
        );
    }
}
