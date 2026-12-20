// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/roots/roots-inl.h, src/roots/roots.cc, src/roots/roots.h

use crate::include::v8_internal::Internals;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bounds::IsInRange_usize_usize;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_ff5e1};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_Tagged_Object_244_d91a7,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::ContextCell;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::slots::{FullObjectSlot, internal_kSlotDataSize_e5c4a};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged_1340, Tagged_HeapObject, Tagged_Object, Tagged_ReadOnly_ArgumentsMarker,
    Tagged_ReadOnly_ArrayList, Tagged_ReadOnly_Boolean, Tagged_ReadOnly_ByteArray, Tagged_ReadOnly_Cell,
    Tagged_ReadOnly_ContextCell, Tagged_ReadOnly_DescriptorArray, Tagged_ReadOnly_EnumCache,
    Tagged_ReadOnly_ExceptionHole, Tagged_ReadOnly_False, Tagged_ReadOnly_FeedbackCell,
    Tagged_ReadOnly_FeedbackMetadata, Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_HashSeedWrapper,
    Tagged_ReadOnly_HashTableHole, Tagged_ReadOnly_HeapNumber, Tagged_ReadOnly_InterceptorInfo,
    Tagged_ReadOnly_InternalizedString, Tagged_ReadOnly_Map, Tagged_ReadOnly_NameDictionary, Tagged_ReadOnly_Null,
    Tagged_ReadOnly_NumberDictionary, Tagged_ReadOnly_OptimizedOut, Tagged_ReadOnly_OrderedHashMap,
    Tagged_ReadOnly_OrderedHashSet, Tagged_ReadOnly_OrderedNameDictionary, Tagged_ReadOnly_PromiseHole,
    Tagged_ReadOnly_PropertyArray, Tagged_ReadOnly_PropertyCellHole, Tagged_ReadOnly_RegisteredSymbolTable,
    Tagged_ReadOnly_ScopeInfo, Tagged_ReadOnly_SelfReferenceMarker, Tagged_ReadOnly_StaleRegister,
    Tagged_ReadOnly_String_, Tagged_ReadOnly_SwissNameDictionary, Tagged_ReadOnly_Symbol, Tagged_ReadOnly_TdzHole,
    Tagged_ReadOnly_TerminationException, Tagged_ReadOnly_TheHole, Tagged_ReadOnly_True, Tagged_ReadOnly_Undefined,
    Tagged_ReadOnly_UninitializedHole, Tagged_ReadOnly_WasmNull, Tagged_ReadOnly_WeakArrayList,
    Tagged_ReadOnly_WeakFixedArray, Tagged_ad52, Tagged_ba1b, Tagged_eaed, internal_Tagged_c3d49,
};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, VisitorSynchronization, root};
use crate::src::wasm::wasm_objects::WasmNull;

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn op_lt(lhs: RootIndex, rhs: RootIndex) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn op_inc(index: *mut RootIndex) -> RootIndex {
    *index = (*index).wrapping_add(1);
    *index
}

impl RootsTable {
    #[inline]
    pub unsafe fn IsRootHandleLocation(this: *const Self, handle_location: *mut usize, index: *mut RootIndex) -> bool {
        let location = FullObjectSlot::new_usize_ptr(handle_location);
        let first_root = FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[0]);
        let last_root =
            FullObjectSlot::new_usize_ptr((&raw const (*this).roots_ as *const usize).add(Self::kEntriesCount));
        if location.base.op_ge(last_root.base) {
            return false;
        }
        if location.base.op_lt(first_root.base) {
            return false;
        }
        *index = location.base.op_sub_T::<{ internal_kSlotDataSize_e5c4a }>(first_root.base) as RootIndex;
        true
    }

    pub unsafe fn IsRootHandle_HeapObject(
        this: *const Self,
        handle: Handle<HeapObject>,
        index: *mut RootIndex,
    ) -> bool {
        // This can't use handle.location() because it is called from places
        // where handle dereferencing is disallowed. Comparing the handle's
        // location against the root handle list is safe though.
        let handle_location = handle.base.address() as *mut usize;
        Self::IsRootHandleLocation(this, handle_location, index)
    }

    #[inline(always)]
    pub unsafe fn A_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kA_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn AggregateError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kAggregateError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Arguments_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArguments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ArrayBuffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ArrayIterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArrayIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArray_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn B_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kB_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn BigInt64Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kBigInt64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn BigInt_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kBigInt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn BigUint64Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kBigUint64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Boolean_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kBoolean_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn C_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn CompileError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kCompileError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn D_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kD_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kDate_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Deferred_Module_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kDeferred_Module_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn E_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kE_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn EvalError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEvalError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn F_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kF_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn FinalizationRegistry_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFinalizationRegistry_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Float16Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFloat16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Float32Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFloat32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Float64Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFloat64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Function_prototype_apply_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFunction_prototype_apply_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Function_prototype_call_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFunction_prototype_call_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFunction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn G_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kG_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Generator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kGenerator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn H_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kH_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn I_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kI_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInfinity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Int16Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInt16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Int32Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInt32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Int8Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInt8Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Invalid_Date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInvalid_Date_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn J_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kJ_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn K_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kK_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn L_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kL_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn LinkError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kLinkError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn M_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kM_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn MapIterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kMapIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Map_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kMap_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Module_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kModule_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn NFC_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNFC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn NFD_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNFD_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn NFKC_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNFKC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn NFKD_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNFKD_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn N_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kN_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn NaN_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNaN_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Number_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNumber_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn O_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kO_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Object_prototype_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kObject_prototype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kObject_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn P_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kP_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Promise_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPromise_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Proxy_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kProxy_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Q_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kQ_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn R_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kR_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn RangeError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kRangeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ReferenceError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kReferenceError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ReflectGet_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kReflectGet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ReflectHas_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kReflectHas_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn RegExp_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kRegExp_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ResizableArrayBuffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kResizableArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn RuntimeError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kRuntimeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn S_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kS_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Script_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kScript_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SegmentIterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSegmentIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Segments_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSegments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SetIterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSetIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Set_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ShadowRealm_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kShadowRealm_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SharedArrayBuffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn String_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kString_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SuppressedError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSuppressedError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SuspendError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSuspendError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_iterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_match_all_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_match_all_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_replace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_replace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_species_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_species_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_split_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_split_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Symbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSymbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn SyntaxError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSyntaxError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn T_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kT_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn TypeError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTypeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn TypedArrayLength_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTypedArrayLength_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn URIError_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kURIError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn UTC_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUTC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn U_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kU_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Uint16Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUint16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Uint32Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUint32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Uint8Array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUint8Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Uint8ClampedArray_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUint8ClampedArray_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn V_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kV_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn W_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kW_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn WeakMap_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWeakMap_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn WeakRef_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWeakRef_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn WeakSet_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWeakSet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn WebAssemblyException_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWebAssemblyException_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn WebAssemblyModule_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWebAssemblyModule_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn X_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kX_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Y_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kY_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn Z_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kZ_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ka_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn access_check_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAccessCheckInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accessor_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAccessorInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAccessorPairMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accounting_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kaccounting_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn add_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kadd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn adoptText_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kadoptText_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kAliasedArgumentsEntryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAllocationSiteMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn alphabet_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kalphabet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn always_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kalways_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ampersand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kampersand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn anonymous_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kanonymous_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn apply_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kapply_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn approximatelySign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kapproximatelySign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(this: *mut Self) -> Handle<ReadOnly<ArgumentsMarker>> {
        Handle::<ReadOnly<ArgumentsMarker>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArgumentsMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::karguments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::karguments_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kArrayBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::karray_buffer_wasm_memory_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_list_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kArrayListMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn array_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::karray_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn as_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kas_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_ack_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_bel_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_bs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_can_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_can_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_cr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_dc1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_dc2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_dc3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_dc4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_del_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_del_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_dle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_em_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_em_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_enq_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_eot_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_esc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_etb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_etx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_ff_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_fs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_gs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_ht_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_lf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_nak_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_nul_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_rs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_si_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_si_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_so_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_so_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_soh_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_stx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_sub_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_syn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_us_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_us_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kascii_vt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn assert_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kassert_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn asterisk_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kasterisk_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kasync_dispose_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kAsyncGeneratorRequestMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kasync_iterator_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAsyncResumeTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn async_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kasync_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn at_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kat_sign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kAtomRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn auto_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kauto_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backslash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbackslash_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backtick_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbacktick_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn baseName_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbaseName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(this: *mut Self) -> Handle<ReadOnly<BasicBlockCountersMarker>> {
        Handle::<ReadOnly<BasicBlockCountersMarker>>::new_usize_ptr(
            Self::handle_at(this, root_index::kBasicBlockCountersMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bigint_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBigIntMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn bigint_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbigint_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bind_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbind_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn blank_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kblank_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBooleanMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn boolean_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kboolean_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kboolean_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bound__string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbound__string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn breakType_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbreakType_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn break_point_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBreakPointInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn break_point_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBreakPointMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn buffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kByteArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbyte_length_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kbyte_offset_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBytecodeArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kBytecodeWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendarId_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcalendarId_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendarName_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcalendarName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcalendar_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendars_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcalendars_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn call_site_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCallSiteInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcall_site_info_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn callable_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCallableTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn callback_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCallbackTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn callee_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcallee_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caller_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcaller_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cardinal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcardinal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caret_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcaret_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caseFirst_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcaseFirst_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cause_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcause_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ceil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kceil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn character_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcharacter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kClassBoilerplateMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kclass_fields_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn class_positions_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kClassPositionsMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kclass_positions_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kclose_brace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kclose_bracket_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kclose_parenthesis_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kClosureFeedbackCellArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCodeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCodeWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn collation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcollation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn collations_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcollations_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcolon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn column_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcolumn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn comma_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcomma_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compactDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcompactDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compact_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcompact_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compare_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcompare_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn computed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcomputed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn configurable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconfigurable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconjunction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kConsOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kConsTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn console_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconsole_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constrain_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconstrain_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn construct_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconstruct_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kconstructor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn context_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kContextCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn coverage_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCoverageInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCppGCManagedBaseMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kCppHeapExternalMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn currencyDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcurrencyDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currencySign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcurrencySign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currency_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcurrency_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn current_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kcurrent_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dateAdd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdateAdd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dateFromFields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdateFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dateStyle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdateStyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dateTimeField_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdateTimeField_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dateUntil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdateUntil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdate_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dayOfWeek_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdayOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dayOfYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdayOfYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dayPeriod_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdayPeriod_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kday_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn daysDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdaysDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn daysInMonth_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdaysInMonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn daysInWeek_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdaysInWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn daysInYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdaysInYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdays_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn debug_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kDebugInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kDebugScriptScopeInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn decimal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdecimal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdefault_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn defer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdefer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn defineProperty_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdefineProperty_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn deleteProperty_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdeleteProperty_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kDescriptorArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn detached_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdetached_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn detached_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kdetached_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn dialect_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdialect_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kDictionaryTemplateInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn digital_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdigital_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn direction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdirection_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disambiguation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdisambiguation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdisjunction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kdispose_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn disposed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdisposed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dollar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdollar_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn done_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dotAll_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdotAll_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_brand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_brand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_catch_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_catch_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_default_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_for_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_generator_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_home_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_new_target_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_repl_result_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_result_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_static_home_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_switch_tag_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdot_this_function_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kdouble_quotes_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kDoubleStringCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ke_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eight_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::keight_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn element_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kelement_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kelements_transition_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kEmbedderDataArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(
        this: *mut Self,
    ) -> Handle<ReadOnly<ArrayBoilerplateDescription>> {
        Handle::<ReadOnly<ArrayBoilerplateDescription>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyArrayBoilerplateDescription).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(this: *mut Self) -> Handle<ReadOnly<ArrayList>> {
        Handle::<ReadOnly<ArrayList>>::new_usize_ptr(Self::handle_at(this, root_index::kEmptyArrayList).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_byte_array(this: *mut Self) -> Handle<ReadOnly<ByteArray>> {
        Handle::<ReadOnly<ByteArray>>::new_usize_ptr(Self::handle_at(this, root_index::kEmptyByteArray).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(this: *mut Self) -> Handle<ReadOnly<ClosureFeedbackCellArray>> {
        Handle::<ReadOnly<ClosureFeedbackCellArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyClosureFeedbackCellArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(this: *mut Self) -> Handle<ReadOnly<DescriptorArray>> {
        Handle::<ReadOnly<DescriptorArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyDescriptorArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle<ReadOnly<EnumCache>> {
        Handle::<ReadOnly<EnumCache>>::new_usize_ptr(Self::handle_at(this, root_index::kEmptyEnumCache).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(this: *mut Self) -> Handle<ReadOnly<FeedbackMetadata>> {
        Handle::<ReadOnly<FeedbackMetadata>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyFeedbackMetadata).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle<ReadOnly<FixedArray>> {
        Handle::<ReadOnly<FixedArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyFixedArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyFunctionScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(
        this: *mut Self,
    ) -> Handle<ReadOnly<ObjectBoilerplateDescription>> {
        Handle::<ReadOnly<ObjectBoilerplateDescription>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyObjectBoilerplateDescription).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(this: *mut Self) -> Handle<ReadOnly<OrderedHashMap>> {
        Handle::<ReadOnly<OrderedHashMap>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyOrderedHashMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(this: *mut Self) -> Handle<ReadOnly<OrderedHashSet>> {
        Handle::<ReadOnly<OrderedHashSet>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyOrderedHashSet).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(this: *mut Self) -> Handle<ReadOnly<OrderedNameDictionary>> {
        Handle::<ReadOnly<OrderedNameDictionary>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyOrderedPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(this: *mut Self) -> Handle<ReadOnly<PropertyArray>> {
        Handle::<ReadOnly<PropertyArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyPropertyArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(this: *mut Self) -> Handle<ReadOnly<NameDictionary>> {
        Handle::<ReadOnly<NameDictionary>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::new_usize_ptr(Self::handle_at(this, root_index::kEmptyScopeInfo).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> Handle<ReadOnly<NumberDictionary>> {
        Handle::<ReadOnly<NumberDictionary>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptySlowElementDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kempty_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(this: *mut Self) -> Handle<ReadOnly<SwissNameDictionary>> {
        Handle::<ReadOnly<SwissNameDictionary>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptySwissPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(this: *mut Self) -> Handle<ReadOnly<RegisteredSymbolTable>> {
        Handle::<ReadOnly<RegisteredSymbolTable>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptySymbolTable).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(this: *mut Self) -> Handle<ReadOnly<WeakArrayList>> {
        Handle::<ReadOnly<WeakArrayList>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyWeakArrayList).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(this: *mut Self) -> Handle<ReadOnly<WeakFixedArray>> {
        Handle::<ReadOnly<WeakFixedArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEmptyWeakFixedArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn endRange_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kendRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn engineering_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kengineering_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn enum_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kEnumCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn enumerable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kenumerable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kEphemeronHashTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn epochMilliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kepochMilliseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn epochNanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kepochNanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn equals_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kequals_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eraYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::keraYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn era_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kera_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_end_pos_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_message_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_script_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_script_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kErrorStackDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_stack_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_start_pos_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerror_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn errors_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kerrors_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eval_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::keval_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exceptZero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexceptZero_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exception(this: *mut Self) -> Handle<ReadOnly<ExceptionHole>> {
        Handle::<ReadOnly<ExceptionHole>>::new_usize_ptr(Self::handle_at(this, root_index::kException).base.location())
    }

    #[inline(always)]
    pub unsafe fn exception_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexception_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexclamation_mark_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexec_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn expand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexpand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponentInteger_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexponentInteger_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponentMinusSign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexponentMinusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponentSeparator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kexponentSeparator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kExternalInternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kExternalInternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kExternalMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fallback_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfallback_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn false_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfalse_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn false_value(this: *mut Self) -> Handle<ReadOnly<False>> {
        Handle::<ReadOnly<False>>::new_usize_ptr(Self::handle_at(this, root_index::kFalseValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFeedbackMetadataArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kFeedbackVectorMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn firstDayOfWeek_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfirstDayOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn firstDay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfirstDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfirst_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn five_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfive_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kFixedCOWArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kFixedDoubleArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn flags_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kflags_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn floor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfloor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kForInEnumeratorHolderMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn foreign_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kForeignMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn formatMatcher_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kformatMatcher_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn format_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kformat_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn four_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fraction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfraction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractionalDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfractionalDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractionalSecondDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfractionalSecondDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractionalSecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfractionalSecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn free_space_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kFreeSpaceMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn from_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfrom_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn frozen_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kfrozen_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn full_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfull_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_native_code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfunction_native_code_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfunction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFunctionTemplateInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kFunctionTemplateRareDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kfunction_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn g_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kg_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn getOffsetNanosecondsFor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgetOffsetNanosecondsFor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn getOwnPropertyDescriptor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgetOwnPropertyDescriptor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn getPossibleInstantsFor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgetPossibleInstantsFor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn getPrototypeOf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgetPrototypeOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn getTimeZoneTransition_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgetTimeZoneTransition_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kget_space_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kget_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn globalThis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kglobalThis_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kGlobalDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kGlobalPropertyCellMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kglobal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kGlobalThisBindingScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn granularity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgranularity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn grapheme_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgrapheme_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn greater_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgreater_than_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn group_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgroup_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn groups_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgroups_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn growable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kgrowable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h11_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kh11_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h12_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kh12_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h23_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kh23_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h24_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kh24_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kh_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn halfCeil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khalfCeil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn halfEven_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khalfEven_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn halfExpand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khalfExpand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn halfFloor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khalfFloor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn halfTrunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khalfTrunc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hasIndices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khasIndices_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::khas_instance_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khas_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_seed(this: *mut Self) -> Handle<ReadOnly<HashSeedWrapper>> {
        Handle::<ReadOnly<HashSeedWrapper>>::new_usize_ptr(Self::handle_at(this, root_index::kHashSeed).base.location())
    }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kHashSeedWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khash_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(this: *mut Self) -> Handle<ReadOnly<HashTableHole>> {
        Handle::<ReadOnly<HashTableHole>>::new_usize_ptr(
            Self::handle_at(this, root_index::kHashTableHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kHashTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kHeapNumberMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hole_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kHoleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hole_nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(Self::handle_at(this, root_index::kHoleNanValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn hour12_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khour12_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hourCycle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khourCycle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hourCycles_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khourCycles_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hoursDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khoursDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hoursInDay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khoursInDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::khours_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn i_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ki_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kid_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ideo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kideo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignoreCase_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kignoreCase_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignorePunctuation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kignorePunctuation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::killegal_access_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::killegal_argument_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn immutable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kimmutable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn inLeapYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinLeapYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn index_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kindex_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn indices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kindices_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinfinity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(Self::handle_at(this, root_index::kInfinityValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn input_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinput_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinstance_members_initializer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kInstructionStreamMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinteger_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kInterceptorInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kInterpreterDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kinterpreter_trampoline_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kintl_fallback_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(this: *mut Self) -> Handle<ReadOnly<Cell>> {
        Handle::<ReadOnly<Cell>>::new_usize_ptr(
            Self::handle_at(this, root_index::kInvalidPrototypeValidityCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kIrRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn isExtensible_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisExtensible_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isWordLike_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisWordLike_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kis_concat_spreadable_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kiso8601_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoDay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoHour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoHour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoMicrosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoMicrosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoMillisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoMillisecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoMinute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoMinute_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoMonth_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoMonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoNanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoNanosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoSecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoSecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn isoYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kisoYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kiterator_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn j_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kj_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn jsMemoryEstimate_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kjsMemoryEstimate_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn jsMemoryRange_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kjsMemoryRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn k_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kk_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn kana_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kkana_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn keys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kkeys_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn l_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kl_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn languageDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klanguageDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn language_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klanguage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn largestUnit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klargestUnit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn lastIndex_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klastIndex_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klast_chunk_handling_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_80_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_81_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_81_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_82_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_82_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_83_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_83_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_84_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_84_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_85_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_85_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_86_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_86_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_87_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_87_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_88_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_88_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_89_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_89_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8a_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8b_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8c_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8d_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8e_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_8f_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_90_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_90_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_91_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_91_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_92_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_92_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_93_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_93_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_94_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_94_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_95_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_95_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_96_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_96_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_97_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_97_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_98_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_98_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_99_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_99_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9a_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9b_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9c_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9d_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9e_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_9f_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_a9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_aa_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ab_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ac_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ad_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ae_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_af_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_af_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_b9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ba_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_bb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_bc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_bd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_be_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_be_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_bf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_c9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ca_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_cb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_cc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_cd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ce_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_cf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_d9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_da_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_da_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_db_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_db_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_dc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_dd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_de_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_de_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_df_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_df_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_e9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ea_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_eb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ec_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ee_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ef_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_f9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_fa_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_fb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_fc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_fd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_fe_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klatin1_ff_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klength_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn lessPrecision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klessPrecision_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn less_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kless_than_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn let_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn letter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kletter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn line_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kline_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn linear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klinear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn list_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klist_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn literal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kliteral_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn load_handler1_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kLoadHandler1Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kLoadHandler2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler3_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kLoadHandler3Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler4_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kLoadHandler4Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler5_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kLoadHandler5Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn localeMatcher_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klocaleMatcher_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn locale_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klocale_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn long_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klong_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn loose_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kloose_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn lower_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::klower_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ltr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kltr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn m_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::km_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell(this: *mut Self) -> Handle<ReadOnly<FeedbackCell>> {
        Handle::<ReadOnly<FeedbackCell>>::new_usize_ptr(
            Self::handle_at(this, root_index::kManyClosuresCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kManyClosuresCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn match_all_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kmatch_all_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn match_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kmatch_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmax_byte_length_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn max_safe_integer(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(
            Self::handle_at(this, root_index::kMaxSafeInteger).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn max_uint_32(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(Self::handle_at(this, root_index::kMaxUInt32).base.location())
    }

    #[inline(always)]
    pub unsafe fn maximumFractionDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmaximumFractionDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn maximumSignificantDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmaximumSignificantDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn medium_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmedium_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kMegaDomHandlerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kmega_dom_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmegamorphic_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn mergeFields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmergeFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn message_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kJSMessageObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn message_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmessage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn meta_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kMetaMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn meta_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmeta_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microsecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmicrosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microsecondsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmicrosecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmicroseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmillisecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn millisecondsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmillisecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmilliseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn min2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmin2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimalDays_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminimalDays_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimumFractionDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminimumFractionDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimumIntegerDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminimumIntegerDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimumSignificantDigits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminimumSignificantDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minusSign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_0(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminus_0).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_Infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminus_Infinity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(
            Self::handle_at(this, root_index::kMinusInfinityValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminus_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_zero_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(
            Self::handle_at(this, root_index::kMinusZeroValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminute_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutesDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminutesDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kminutes_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSourceTextModuleInfoEntryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn module_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kModuleInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn module_request_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kModuleRequestMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn monthCode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonthCode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn monthDayFromFields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonthDayFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn monthsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonthsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn monthsInYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonthsInYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmonths_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn morePrecision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmorePrecision_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn multiline_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kmultiline_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn n_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kNameDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kname_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNameToIndexHashTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knan_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(Self::handle_at(this, root_index::kNanValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn nanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knanosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanosecondsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knanosecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrowSymbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knarrowSymbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knarrow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::knative_context_index_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNativeScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knative_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn negative_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knegative_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn never_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knever_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn next_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knext_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nine_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knine_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kNoClosuresCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn none_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::knonextensible_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(this: *mut Self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::<ReadOnly<InterceptorInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNoOpIndexedInterceptorInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(this: *mut Self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::<ReadOnly<InterceptorInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kNoOpNamedInterceptorInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn normal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knormal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_equal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knot_equal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::knot_mapped_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn notation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knotation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kNullMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn null_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knull_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knull_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_value(this: *mut Self) -> Handle<ReadOnly<Null>> {
        Handle::<ReadOnly<Null>>::new_usize_ptr(Self::handle_at(this, root_index::kNullValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kNumberDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn number_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knumber_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn number_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knumber_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numberingSystem_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knumberingSystem_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numberingSystems_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knumberingSystems_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::knumeric_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn o_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ko_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kObjectBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kobject_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kObjectTemplateInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kobject_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offsetNanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::koffsetNanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::koffset_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ok_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kok_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kOnHeapBasicBlockProfilerDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kOneClosureCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kOnePointerFillerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn one_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kopen_brace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kopen_bracket_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kopen_parenthesis_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn optimized_out(this: *mut Self) -> Handle<ReadOnly<OptimizedOut>> {
        Handle::<ReadOnly<OptimizedOut>>::new_usize_ptr(
            Self::handle_at(this, root_index::kOptimizedOut).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kOrderedHashMapMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kOrderedHashSetMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kOrderedNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kordinal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn other_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kother_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn overflow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::koverflow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ownKeys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kownKeys_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn p_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kp_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percentSign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpercentSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpercent_sign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpercent_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn pipe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpipe_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plainDate_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kplainDate_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plainTime_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kplainTime_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plusSign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kplusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plus_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kplus_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn position_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kposition_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(this: *mut Self) -> Handle<ReadOnly<FixedArray>> {
        Handle::<ReadOnly<FixedArray>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPreallocatedNumberStringTable).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kPreparseDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn preventExtensions_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpreventExtensions_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kprivate_constructor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpromise_awaited_by_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kPromiseCapabilityMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpromise_debug_message_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpromise_forwarding_handler_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPromiseFulfillReactionJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpromise_handled_by_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_hole_value(this: *mut Self) -> Handle<ReadOnly<PromiseHole>> {
        Handle::<ReadOnly<PromiseHole>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPromiseHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kPromiseReactionMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPromiseRejectReactionJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPromiseResolveThenableJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kpromise_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn property_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kPropertyArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn property_cell_hole_value(this: *mut Self) -> Handle<ReadOnly<PropertyCellHole>> {
        Handle::<ReadOnly<PropertyCellHole>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPropertyCellHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPropertyDescriptorObjectMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kProtectedFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kProtectedWeakFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proto_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kproto_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn prototype_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kPrototypeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kPrototypeSharedClosureInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kprototype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proxy_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kproxy_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn q_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kq_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn quarter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kquarter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn query_colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kquery_colon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn question_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kquestion_mark_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn r_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_json_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kraw_json_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kraw_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn read_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kread_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kRegExpBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kRegExpDataWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kRegExpMatchInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kregexp_result_regexp_input_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kregexp_result_regexp_last_index_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kregexp_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn region_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kregion_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kRegisteredSymbolTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn reject_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kreject_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn relatedYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::krelatedYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn relativeTo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::krelativeTo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn replace_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kreplace_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn resizable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kresizable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn resolve_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kresolve_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn return_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kreturn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn revoke_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::krevoke_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn roundingIncrement_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kroundingIncrement_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn roundingMode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kroundingMode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn roundingPriority_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kroundingPriority_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rtl_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::krtl_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn s_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ks_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn scientific_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kscientific_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn scope_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kScopeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_context_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kScriptContextTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn script_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kScriptMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_or_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kScriptOrModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kscript_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sealed_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::ksealed_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn search_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::ksearch_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn secondsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn segment_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksegment_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn self_reference_marker(this: *mut Self) -> Handle<ReadOnly<SelfReferenceMarker>> {
        Handle::<ReadOnly<SelfReferenceMarker>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSelfReferenceMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn semicolon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksemicolon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sensitivity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksensitivity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sentence_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksentence_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sep_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksep_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSeqOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSeqTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn setPrototypeOf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksetPrototypeOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kset_space_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kset_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seven_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kseven_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::new_usize_ptr(
            Self::handle_at(this, root_index::kShadowRealmScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedFunctionInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedFunctionInfoWrapperMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedSeqOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedSeqTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kshared_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedUncachedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSharedUncachedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn short_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kshort_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn signDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksignDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSimpleNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSimpleNumberDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksingle_quote_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn six_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksix_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn size_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksize_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn slash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kslash_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSlicedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSlicedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSloppyArgumentsElementsMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSmallOrderedHashMapMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSmallOrderedHashSetMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSmallOrderedNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smallestUnit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksmallestUnit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSmiMaxValuePlusOne).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smi_min_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(Self::handle_at(this, root_index::kSmiMinValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn sort_state_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSortStateMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn sourceText_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksourceText_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksource_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_text_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSourceTextModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kspace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn species_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::kspecies_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn split_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(Self::handle_at(this, root_index::ksplit_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn stackTraceLimit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstackTraceLimit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStackFrameInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn stack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstack_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStackTraceInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn stale_register(this: *mut Self) -> Handle<ReadOnly<StaleRegister>> {
        Handle::<ReadOnly<StaleRegister>>::new_usize_ptr(
            Self::handle_at(this, root_index::kStaleRegister).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn standard_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstandard_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn startRange_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstartRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn static_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstatic_initializer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sticky_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksticky_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn store_handler0_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStoreHandler0Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler1_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStoreHandler1Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStoreHandler2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler3_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kStoreHandler3Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn strict_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstrict_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstring_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstring_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stripIfInteger_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstripIfInteger_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kstyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn suppressed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksuppressed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kSwissNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSymbolMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksymbol_species_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ksymbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kSyntheticModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn t_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktarget_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(this: *mut Self) -> Handle<ReadOnly<TdzHole>> {
        Handle::<ReadOnly<TdzHole>>::new_usize_ptr(Self::handle_at(this, root_index::kTdzHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktemplate_literal_function_literal_id_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktemplate_literal_slot_id_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTemplateObjectDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn term_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kterm_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn termination_exception(this: *mut Self) -> Handle<ReadOnly<TerminationException>> {
        Handle::<ReadOnly<TerminationException>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTerminationException).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn textInfo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktextInfo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle<ReadOnly<TheHole>> {
        Handle::<ReadOnly<TheHole>>::new_usize_ptr(Self::handle_at(this, root_index::kTheHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn then_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kthen_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kThinOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kThinTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn this_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kthis_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn three_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kthree_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn throw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kthrow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tilde_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktilde_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timeStyle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimeStyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timeZoneId_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimeZoneId_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timeZoneName_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimeZoneName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timeZone_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimeZone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timeZones_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimeZones_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timed_out_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktimed_out_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn toJSON_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktoJSON_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn toString_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktoString_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kto_primitive_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kto_string_tag_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn total_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktotal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn trailingZeroDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktrailingZeroDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTransitionArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn true_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktrue_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn true_value(this: *mut Self) -> Handle<ReadOnly<True>> {
        Handle::<ReadOnly<True>>::new_usize_ptr(Self::handle_at(this, root_index::kTrueValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn trunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktrunc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTrustedByteArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTrustedFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTrustedForeignMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTrustedWeakFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTuple2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurbofanBitsetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurbofanHeapConstantTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurbofanOtherNumberConstantTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTurbofanRangeTypeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTurbofanUnionTypeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftFloat64RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftFloat64SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftWord32RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftWord32SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftWord64RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kTurboshaftWord64SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktwo_digit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kTwoPointerFillerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn two_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktwo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn type_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ktype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn u_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ku_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncachedExternalInternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncachedExternalInternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncachedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncachedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncompiledDataWithPreparseDataAndJobMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncompiledDataWithPreparseDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncompiledDataWithoutPreparseDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUncompiledDataWithoutPreparseDataWithJobMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_context_cell(this: *mut Self) -> Handle<ReadOnly<ContextCell>> {
        Handle::<ReadOnly<ContextCell>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUndefinedContextCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kUndefinedMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUndefinedNanValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kundefined_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kundefined_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle<ReadOnly<Undefined>> {
        Handle::<ReadOnly<Undefined>>::new_usize_ptr(Self::handle_at(this, root_index::kUndefinedValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn underscore_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunderscore_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicodeSets_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunicodeSets_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunicode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUninitializedHeapNumberMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kuninitialized_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle<ReadOnly<UninitializedHole>> {
        Handle::<ReadOnly<UninitializedHole>>::new_usize_ptr(
            Self::handle_at(this, root_index::kUninitializedValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unitDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunitDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unknown_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunknown_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kunscopables_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn upper_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kupper_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn usage_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kusage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn useGrouping_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kuseGrouping_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn v_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kv_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn valueOf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kvalueOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn value_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kvalue_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn variants_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kvariants_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn w_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kw_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmCapiFunctionDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmContinuationObjectMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_cross_instance_call_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_debug_proxy_cache_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_debug_proxy_names_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmDispatchTableForImportsMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmDispatchTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmExceptionTagMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_exception_tag_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_exception_values_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmExportedFunctionDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmFastApiCallDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmFuncRefMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmImportDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmInternalFunctionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle<ReadOnly<WasmNull>> {
        Handle::<ReadOnly<WasmNull>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmNull).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_null_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmNullMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmResumeDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmStackObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmStringViewIterMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmSuspenderObjectMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWasmTrustedInstanceDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWasmTypeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwasm_uncatchable_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWeakArrayListMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWeakCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(Self::handle_at(this, root_index::kWeakFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::new_usize_ptr(
            Self::handle_at(this, root_index::kWeakHomomorphicFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekInfo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweekInfo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekOfYear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweekOfYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekday_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweekday_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekend_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweekend_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeksDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweeksDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeks_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kweeks_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn with_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwith_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn word_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kword_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn writable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwritable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn written_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kwritten_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn x_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn y_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::ky_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn yearMonthFromFields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyearMonthFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn yearName_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyearName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn yearOfWeek_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyearOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn yearsDisplay_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyearsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn years_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kyears_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn z_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kz_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn zero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(
            Self::handle_at(this, root_index::kzero_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn handle_at(this: *mut Self, index: RootIndex) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(Self::op_index(this, index))
    }
}

#[inline]
pub unsafe fn GetReadOnlyRoots() -> ReadOnlyRoots {
    let shared_ro_heap = IsolateGroup::shared_read_only_heap(IsolateGroup::current());
    // If this check fails in code that runs during initialization use
    // EarlyGetReadOnlyRoots instead.
    ReadOnlyRoots::new_usize_ptr(&raw mut (*shared_ro_heap).read_only_roots_ as *mut usize)
}

impl ReadOnlyRoots {
    #[inline(always)]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self::new_Isolate_ptr(Isolate::FromHeap(heap)) }

    #[inline(always)]
    pub unsafe fn new_Isolate_ptr(isolate: *const Isolate) -> Self {
        Self {
            read_only_roots_: RootsTable::read_only_roots_begin(Isolate::roots_table_const(isolate)).base.address()
                as *mut usize,
        }
    }

    #[inline(always)]
    pub unsafe fn new_LocalIsolate_ptr(isolate: *mut LocalIsolate) -> Self {
        (*LocalIsolate::factory(isolate)).read_only_roots()
    }

    #[inline(always)]
    pub unsafe fn A_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_A_string() }

    #[inline(always)]
    pub unsafe fn AggregateError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_AggregateError_string()
    }

    #[inline(always)]
    pub unsafe fn Arguments_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Arguments_string() }

    #[inline(always)]
    pub unsafe fn ArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ArrayBuffer_string() }

    #[inline(always)]
    pub unsafe fn ArrayIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_ArrayIterator_string()
    }

    #[inline(always)]
    pub unsafe fn Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Array_string() }

    #[inline(always)]
    pub unsafe fn B_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_B_string() }

    #[inline(always)]
    pub unsafe fn BigInt64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_BigInt64Array_string()
    }

    #[inline(always)]
    pub unsafe fn BigInt_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_BigInt_string() }

    #[inline(always)]
    pub unsafe fn BigUint64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_BigUint64Array_string()
    }

    #[inline(always)]
    pub unsafe fn Boolean_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Boolean_string() }

    #[inline(always)]
    pub unsafe fn C_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_C_string() }

    #[inline(always)]
    pub unsafe fn CompileError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_CompileError_string()
    }

    #[inline(always)]
    pub unsafe fn D_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_D_string() }

    #[inline(always)]
    pub unsafe fn Date_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Date_string() }

    #[inline(always)]
    pub unsafe fn Deferred_Module_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Deferred_Module_string()
    }

    #[inline(always)]
    pub unsafe fn E_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_E_string() }

    #[inline(always)]
    pub unsafe fn Error_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Error_string() }

    #[inline(always)]
    pub unsafe fn EvalError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_EvalError_string() }

    #[inline(always)]
    pub unsafe fn F_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_F_string() }

    #[inline(always)]
    pub unsafe fn FinalizationRegistry_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_FinalizationRegistry_string()
    }

    #[inline(always)]
    pub unsafe fn Float16Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Float16Array_string()
    }

    #[inline(always)]
    pub unsafe fn Float32Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Float32Array_string()
    }

    #[inline(always)]
    pub unsafe fn Float64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Float64Array_string()
    }

    #[inline(always)]
    pub unsafe fn Function_prototype_apply_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Function_prototype_apply_string()
    }

    #[inline(always)]
    pub unsafe fn Function_prototype_call_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Function_prototype_call_string()
    }

    #[inline(always)]
    pub unsafe fn Function_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Function_string() }

    #[inline(always)]
    pub unsafe fn G_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_G_string() }

    #[inline(always)]
    pub unsafe fn Generator_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Generator_string() }

    #[inline(always)]
    pub unsafe fn H_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_H_string() }

    #[inline(always)]
    pub unsafe fn I_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_I_string() }

    #[inline(always)]
    pub unsafe fn Infinity_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Infinity_string() }

    #[inline(always)]
    pub unsafe fn Int16Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Int16Array_string() }

    #[inline(always)]
    pub unsafe fn Int32Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Int32Array_string() }

    #[inline(always)]
    pub unsafe fn Int8Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Int8Array_string() }

    #[inline(always)]
    pub unsafe fn Invalid_Date_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Invalid_Date_string()
    }

    #[inline(always)]
    pub unsafe fn Iterator_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Iterator_string() }

    #[inline(always)]
    pub unsafe fn J_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_J_string() }

    #[inline(always)]
    pub unsafe fn K_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_K_string() }

    #[inline(always)]
    pub unsafe fn L_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_L_string() }

    #[inline(always)]
    pub unsafe fn LinkError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_LinkError_string() }

    #[inline(always)]
    pub unsafe fn M_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_M_string() }

    #[inline(always)]
    pub unsafe fn MapIterator_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_MapIterator_string() }

    #[inline(always)]
    pub unsafe fn Map_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Map_string() }

    #[inline(always)]
    pub unsafe fn Module_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Module_string() }

    #[inline(always)]
    pub unsafe fn NFC_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_NFC_string() }

    #[inline(always)]
    pub unsafe fn NFD_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_NFD_string() }

    #[inline(always)]
    pub unsafe fn NFKC_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_NFKC_string() }

    #[inline(always)]
    pub unsafe fn NFKD_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_NFKD_string() }

    #[inline(always)]
    pub unsafe fn N_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_N_string() }

    #[inline(always)]
    pub unsafe fn NaN_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_NaN_string() }

    #[inline(always)]
    pub unsafe fn Number_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Number_string() }

    #[inline(always)]
    pub unsafe fn O_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_O_string() }

    #[inline(always)]
    pub unsafe fn Object_prototype_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Object_prototype_string()
    }

    #[inline(always)]
    pub unsafe fn Object_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Object_string() }

    #[inline(always)]
    pub unsafe fn P_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_P_string() }

    #[inline(always)]
    pub unsafe fn Promise_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Promise_string() }

    #[inline(always)]
    pub unsafe fn Proxy_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Proxy_string() }

    #[inline(always)]
    pub unsafe fn Q_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Q_string() }

    #[inline(always)]
    pub unsafe fn R_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_R_string() }

    #[inline(always)]
    pub unsafe fn RangeError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_RangeError_string() }

    #[inline(always)]
    pub unsafe fn ReferenceError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_ReferenceError_string()
    }

    #[inline(always)]
    pub unsafe fn ReflectGet_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ReflectGet_string() }

    #[inline(always)]
    pub unsafe fn ReflectHas_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ReflectHas_string() }

    #[inline(always)]
    pub unsafe fn RegExp_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_RegExp_string() }

    #[inline(always)]
    pub unsafe fn ResizableArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_ResizableArrayBuffer_string()
    }

    #[inline(always)]
    pub unsafe fn RuntimeError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_RuntimeError_string()
    }

    #[inline(always)]
    pub unsafe fn S_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_S_string() }

    #[inline(always)]
    pub unsafe fn Script_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Script_string() }

    #[inline(always)]
    pub unsafe fn SegmentIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_SegmentIterator_string()
    }

    #[inline(always)]
    pub unsafe fn Segments_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Segments_string() }

    #[inline(always)]
    pub unsafe fn SetIterator_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_SetIterator_string() }

    #[inline(always)]
    pub unsafe fn Set_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Set_string() }

    #[inline(always)]
    pub unsafe fn ShadowRealm_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ShadowRealm_string() }

    #[inline(always)]
    pub unsafe fn SharedArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_SharedArrayBuffer_string()
    }

    #[inline(always)]
    pub unsafe fn String_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_String_string() }

    #[inline(always)]
    pub unsafe fn SuppressedError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_SuppressedError_string()
    }

    #[inline(always)]
    pub unsafe fn SuspendError_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_SuspendError_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_iterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Symbol_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_match_all_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Symbol_match_all_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_replace_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Symbol_replace_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_species_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Symbol_species_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_split_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Symbol_split_string()
    }

    #[inline(always)]
    pub unsafe fn Symbol_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Symbol_string() }

    #[inline(always)]
    pub unsafe fn SyntaxError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_SyntaxError_string() }

    #[inline(always)]
    pub unsafe fn T_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_T_string() }

    #[inline(always)]
    pub unsafe fn TypeError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_TypeError_string() }

    #[inline(always)]
    pub unsafe fn TypedArrayLength_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_TypedArrayLength_string()
    }

    #[inline(always)]
    pub unsafe fn URIError_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_URIError_string() }

    #[inline(always)]
    pub unsafe fn UTC_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_UTC_string() }

    #[inline(always)]
    pub unsafe fn U_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_U_string() }

    #[inline(always)]
    pub unsafe fn Uint16Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Uint16Array_string() }

    #[inline(always)]
    pub unsafe fn Uint32Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Uint32Array_string() }

    #[inline(always)]
    pub unsafe fn Uint8Array_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Uint8Array_string() }

    #[inline(always)]
    pub unsafe fn Uint8ClampedArray_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_Uint8ClampedArray_string()
    }

    #[inline(always)]
    pub unsafe fn V_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_V_string() }

    #[inline(always)]
    pub unsafe fn W_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_W_string() }

    #[inline(always)]
    pub unsafe fn WeakMap_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_WeakMap_string() }

    #[inline(always)]
    pub unsafe fn WeakRef_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_WeakRef_string() }

    #[inline(always)]
    pub unsafe fn WeakSet_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_WeakSet_string() }

    #[inline(always)]
    pub unsafe fn WebAssemblyException_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_WebAssemblyException_string()
    }

    #[inline(always)]
    pub unsafe fn WebAssemblyModule_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_WebAssemblyModule_string()
    }

    #[inline(always)]
    pub unsafe fn X_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_X_string() }

    #[inline(always)]
    pub unsafe fn Y_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Y_string() }

    #[inline(always)]
    pub unsafe fn Z_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_Z_string() }

    #[inline(always)]
    pub unsafe fn a_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_a_string() }

    #[inline(always)]
    pub unsafe fn access_check_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_access_check_info_map() }

    #[inline(always)]
    pub unsafe fn accessor_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_accessor_info_map() }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(self) -> Tagged_ReadOnly_Map { self.unchecked_accessor_pair_map() }

    #[inline(always)]
    pub unsafe fn accounting_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_accounting_string() }

    #[inline(always)]
    pub unsafe fn add_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_add_string() }

    #[inline(always)]
    pub unsafe fn adoptText_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_adoptText_string() }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_aliased_arguments_entry_map()
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(self) -> Tagged_ReadOnly_Map { self.unchecked_allocation_site_map() }

    #[inline(always)]
    pub unsafe fn alphabet_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_alphabet_string() }

    #[inline(always)]
    pub unsafe fn always_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_always_string() }

    #[inline(always)]
    pub unsafe fn ampersand_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ampersand_string() }

    #[inline(always)]
    pub unsafe fn anonymous_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_anonymous_string() }

    #[inline(always)]
    pub unsafe fn apply_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_apply_string() }

    #[inline(always)]
    pub unsafe fn approximatelySign_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_approximatelySign_string()
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(self) -> Tagged_ReadOnly_ArgumentsMarker { self.unchecked_arguments_marker() }

    #[inline(always)]
    pub unsafe fn arguments_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_arguments_string() }

    #[inline(always)]
    pub unsafe fn arguments_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_arguments_to_string()
    }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_array_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_array_buffer_wasm_memory_symbol()
    }

    #[inline(always)]
    pub unsafe fn array_list_map(self) -> Tagged_ReadOnly_Map { self.unchecked_array_list_map() }

    #[inline(always)]
    pub unsafe fn array_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_array_to_string() }

    #[inline(always)]
    pub unsafe fn as_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_as_string() }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_ack_string() }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_bel_string() }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_bs_string() }

    #[inline(always)]
    pub unsafe fn ascii_can_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_can_string() }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_cr_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_dc1_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_dc2_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_dc3_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_dc4_string() }

    #[inline(always)]
    pub unsafe fn ascii_del_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_del_string() }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_dle_string() }

    #[inline(always)]
    pub unsafe fn ascii_em_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_em_string() }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_enq_string() }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_eot_string() }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_esc_string() }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_etb_string() }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_etx_string() }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_ff_string() }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_fs_string() }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_gs_string() }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_ht_string() }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_lf_string() }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_nak_string() }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_nul_string() }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_rs_string() }

    #[inline(always)]
    pub unsafe fn ascii_si_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_si_string() }

    #[inline(always)]
    pub unsafe fn ascii_so_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_so_string() }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_soh_string() }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_stx_string() }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_sub_string() }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_syn_string() }

    #[inline(always)]
    pub unsafe fn ascii_us_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_us_string() }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ascii_vt_string() }

    #[inline(always)]
    pub unsafe fn assert_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_assert_string() }

    #[inline(always)]
    pub unsafe fn asterisk_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_asterisk_string() }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_async_dispose_symbol() }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_async_generator_request_map()
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_async_iterator_symbol() }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(self) -> Tagged_ReadOnly_Map { self.unchecked_async_resume_task_map() }

    #[inline(always)]
    pub unsafe fn async_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_async_string() }

    #[inline(always)]
    pub unsafe fn at_sign_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_at_sign_string() }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_atom_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn auto_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_auto_string() }

    #[inline(always)]
    pub unsafe fn b_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_b_string() }

    #[inline(always)]
    pub unsafe fn backslash_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_backslash_string() }

    #[inline(always)]
    pub unsafe fn backtick_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_backtick_string() }

    #[inline(always)]
    pub unsafe fn baseName_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_baseName_string() }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(self) -> Tagged_1340 { self.unchecked_basic_block_counters_marker() }

    #[inline(always)]
    pub unsafe fn bigint_map(self) -> Tagged_ReadOnly_Map { self.unchecked_bigint_map() }

    #[inline(always)]
    pub unsafe fn bigint_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_bigint_string() }

    #[inline(always)]
    pub unsafe fn bind_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_bind_string() }

    #[inline(always)]
    pub unsafe fn blank_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_blank_string() }

    #[inline(always)]
    pub unsafe fn boolean_map(self) -> Tagged_ReadOnly_Map { self.unchecked_boolean_map() }

    #[inline(always)]
    pub unsafe fn boolean_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_boolean_string() }

    #[inline(always)]
    pub unsafe fn boolean_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_boolean_to_string() }

    #[inline(always)]
    pub unsafe fn bound__string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_bound__string() }

    #[inline(always)]
    pub unsafe fn breakType_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_breakType_string() }

    #[inline(always)]
    pub unsafe fn break_point_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_break_point_info_map() }

    #[inline(always)]
    pub unsafe fn break_point_map(self) -> Tagged_ReadOnly_Map { self.unchecked_break_point_map() }

    #[inline(always)]
    pub unsafe fn buffer_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_buffer_string() }

    #[inline(always)]
    pub unsafe fn byte_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_byte_array_map() }

    #[inline(always)]
    pub unsafe fn byte_length_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_byte_length_string() }

    #[inline(always)]
    pub unsafe fn byte_offset_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_byte_offset_string() }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_bytecode_array_map() }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(self) -> Tagged_ReadOnly_Map { self.unchecked_bytecode_wrapper_map() }

    #[inline(always)]
    pub unsafe fn c_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_c_string() }

    #[inline(always)]
    pub unsafe fn calendarId_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_calendarId_string() }

    #[inline(always)]
    pub unsafe fn calendarName_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_calendarName_string()
    }

    #[inline(always)]
    pub unsafe fn calendar_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_calendar_string() }

    #[inline(always)]
    pub unsafe fn calendars_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_calendars_string() }

    #[inline(always)]
    pub unsafe fn call_site_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_call_site_info_map() }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_call_site_info_symbol() }

    #[inline(always)]
    pub unsafe fn callable_task_map(self) -> Tagged_ReadOnly_Map { self.unchecked_callable_task_map() }

    #[inline(always)]
    pub unsafe fn callback_task_map(self) -> Tagged_ReadOnly_Map { self.unchecked_callback_task_map() }

    #[inline(always)]
    pub unsafe fn callee_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_callee_string() }

    #[inline(always)]
    pub unsafe fn caller_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_caller_string() }

    #[inline(always)]
    pub unsafe fn cardinal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_cardinal_string() }

    #[inline(always)]
    pub unsafe fn caret_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_caret_string() }

    #[inline(always)]
    pub unsafe fn caseFirst_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_caseFirst_string() }

    #[inline(always)]
    pub unsafe fn cause_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_cause_string() }

    #[inline(always)]
    pub unsafe fn ceil_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ceil_string() }

    #[inline(always)]
    pub unsafe fn cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_cell_map() }

    #[inline(always)]
    pub unsafe fn character_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_character_string() }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(self) -> Tagged_ReadOnly_Map { self.unchecked_class_boilerplate_map() }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_class_fields_symbol() }

    #[inline(always)]
    pub unsafe fn class_positions_map(self) -> Tagged_ReadOnly_Map { self.unchecked_class_positions_map() }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_class_positions_symbol() }

    #[inline(always)]
    pub unsafe fn close_brace_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_close_brace_string() }

    #[inline(always)]
    pub unsafe fn close_bracket_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_close_bracket_string()
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_close_parenthesis_string()
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_closure_feedback_cell_array_map()
    }

    #[inline(always)]
    pub unsafe fn code_map(self) -> Tagged_ReadOnly_Map { self.unchecked_code_map() }

    #[inline(always)]
    pub unsafe fn code_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_code_string() }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(self) -> Tagged_ReadOnly_Map { self.unchecked_code_wrapper_map() }

    #[inline(always)]
    pub unsafe fn collation_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_collation_string() }

    #[inline(always)]
    pub unsafe fn collations_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_collations_string() }

    #[inline(always)]
    pub unsafe fn colon_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_colon_string() }

    #[inline(always)]
    pub unsafe fn column_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_column_string() }

    #[inline(always)]
    pub unsafe fn comma_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_comma_string() }

    #[inline(always)]
    pub unsafe fn compactDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_compactDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn compact_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_compact_string() }

    #[inline(always)]
    pub unsafe fn compare_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_compare_string() }

    #[inline(always)]
    pub unsafe fn computed_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_computed_string() }

    #[inline(always)]
    pub unsafe fn configurable_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_configurable_string()
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_conjunction_string() }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_cons_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_cons_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn console_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_console_string() }

    #[inline(always)]
    pub unsafe fn constrain_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_constrain_string() }

    #[inline(always)]
    pub unsafe fn construct_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_construct_string() }

    #[inline(always)]
    pub unsafe fn constructor_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_constructor_string() }

    #[inline(always)]
    pub unsafe fn context_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_context_cell_map() }

    #[inline(always)]
    pub unsafe fn coverage_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_coverage_info_map() }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(self) -> Tagged_ReadOnly_Map { self.unchecked_cpp_gc_managed_base_map() }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(self) -> Tagged_ReadOnly_Map { self.unchecked_cpp_heap_external_map() }

    #[inline(always)]
    pub unsafe fn currencyDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_currencyDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn currencySign_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_currencySign_string()
    }

    #[inline(always)]
    pub unsafe fn currency_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_currency_string() }

    #[inline(always)]
    pub unsafe fn current_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_current_string() }

    #[inline(always)]
    pub unsafe fn d_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_d_string() }

    #[inline(always)]
    pub unsafe fn dateAdd_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dateAdd_string() }

    #[inline(always)]
    pub unsafe fn dateFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dateFromFields_string()
    }

    #[inline(always)]
    pub unsafe fn dateStyle_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dateStyle_string() }

    #[inline(always)]
    pub unsafe fn dateTimeField_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dateTimeField_string()
    }

    #[inline(always)]
    pub unsafe fn dateUntil_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dateUntil_string() }

    #[inline(always)]
    pub unsafe fn date_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_date_to_string() }

    #[inline(always)]
    pub unsafe fn dayOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dayOfWeek_string() }

    #[inline(always)]
    pub unsafe fn dayOfYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dayOfYear_string() }

    #[inline(always)]
    pub unsafe fn dayPeriod_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dayPeriod_string() }

    #[inline(always)]
    pub unsafe fn day_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_day_string() }

    #[inline(always)]
    pub unsafe fn daysDisplay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_daysDisplay_string() }

    #[inline(always)]
    pub unsafe fn daysInMonth_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_daysInMonth_string() }

    #[inline(always)]
    pub unsafe fn daysInWeek_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_daysInWeek_string() }

    #[inline(always)]
    pub unsafe fn daysInYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_daysInYear_string() }

    #[inline(always)]
    pub unsafe fn days_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_days_string() }

    #[inline(always)]
    pub unsafe fn debug_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_debug_info_map() }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_debug_script_scope_info_map()
    }

    #[inline(always)]
    pub unsafe fn decimal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_decimal_string() }

    #[inline(always)]
    pub unsafe fn default_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_default_string() }

    #[inline(always)]
    pub unsafe fn defer_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_defer_string() }

    #[inline(always)]
    pub unsafe fn defineProperty_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_defineProperty_string()
    }

    #[inline(always)]
    pub unsafe fn deleteProperty_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_deleteProperty_string()
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_descriptor_array_map() }

    #[inline(always)]
    pub unsafe fn detached_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_detached_string() }

    #[inline(always)]
    pub unsafe fn detached_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_detached_symbol() }

    #[inline(always)]
    pub unsafe fn dialect_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dialect_string() }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_dictionary_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn digital_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_digital_string() }

    #[inline(always)]
    pub unsafe fn direction_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_direction_string() }

    #[inline(always)]
    pub unsafe fn disambiguation_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_disambiguation_string()
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_disjunction_string() }

    #[inline(always)]
    pub unsafe fn dispose_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_dispose_symbol() }

    #[inline(always)]
    pub unsafe fn disposed_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_disposed_string() }

    #[inline(always)]
    pub unsafe fn dollar_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dollar_string() }

    #[inline(always)]
    pub unsafe fn done_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_done_string() }

    #[inline(always)]
    pub unsafe fn dotAll_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dotAll_string() }

    #[inline(always)]
    pub unsafe fn dot_brand_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_brand_string() }

    #[inline(always)]
    pub unsafe fn dot_catch_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_catch_string() }

    #[inline(always)]
    pub unsafe fn dot_default_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_default_string() }

    #[inline(always)]
    pub unsafe fn dot_for_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_for_string() }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_generator_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_home_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_new_target_string()
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_repl_result_string()
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_result_string() }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_static_home_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_dot_string() }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_switch_tag_string()
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_dot_this_function_string()
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_double_quotes_string()
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(self) -> Tagged_ReadOnly_Map { self.unchecked_double_string_cache_map() }

    #[inline(always)]
    pub unsafe fn e_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_e_string() }

    #[inline(always)]
    pub unsafe fn eight_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_eight_string() }

    #[inline(always)]
    pub unsafe fn element_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_element_string() }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_elements_transition_symbol()
    }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_embedder_data_array_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(self) -> Tagged_eaed {
        self.unchecked_empty_array_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(self) -> Tagged_ReadOnly_ArrayList { self.unchecked_empty_array_list() }

    #[inline(always)]
    pub unsafe fn empty_byte_array(self) -> Tagged_ReadOnly_ByteArray { self.unchecked_empty_byte_array() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(self) -> Tagged_ad52 {
        self.unchecked_empty_closure_feedback_cell_array()
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(self) -> Tagged_ReadOnly_DescriptorArray {
        self.unchecked_empty_descriptor_array()
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(self) -> Tagged_ReadOnly_EnumCache { self.unchecked_empty_enum_cache() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(self) -> Tagged_ReadOnly_FeedbackMetadata {
        self.unchecked_empty_feedback_metadata()
    }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(self) -> Tagged_ReadOnly_FixedArray { self.unchecked_empty_fixed_array() }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        self.unchecked_empty_function_scope_info()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(self) -> Tagged_ba1b {
        self.unchecked_empty_object_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(self) -> Tagged_ReadOnly_OrderedHashMap {
        self.unchecked_empty_ordered_hash_map()
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(self) -> Tagged_ReadOnly_OrderedHashSet {
        self.unchecked_empty_ordered_hash_set()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(self) -> Tagged_ReadOnly_OrderedNameDictionary {
        self.unchecked_empty_ordered_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(self) -> Tagged_ReadOnly_PropertyArray { self.unchecked_empty_property_array() }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(self) -> Tagged_ReadOnly_NameDictionary {
        self.unchecked_empty_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(self) -> Tagged_ReadOnly_ScopeInfo { self.unchecked_empty_scope_info() }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(self) -> Tagged_ReadOnly_NumberDictionary {
        self.unchecked_empty_slow_element_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_empty_string() }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(self) -> Tagged_ReadOnly_SwissNameDictionary {
        self.unchecked_empty_swiss_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(self) -> Tagged_ReadOnly_RegisteredSymbolTable {
        self.unchecked_empty_symbol_table()
    }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(self) -> Tagged_ReadOnly_WeakArrayList {
        self.unchecked_empty_weak_array_list()
    }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(self) -> Tagged_ReadOnly_WeakFixedArray {
        self.unchecked_empty_weak_fixed_array()
    }

    #[inline(always)]
    pub unsafe fn endRange_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_endRange_string() }

    #[inline(always)]
    pub unsafe fn engineering_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_engineering_string() }

    #[inline(always)]
    pub unsafe fn enum_cache_map(self) -> Tagged_ReadOnly_Map { self.unchecked_enum_cache_map() }

    #[inline(always)]
    pub unsafe fn enumerable_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_enumerable_string() }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(self) -> Tagged_ReadOnly_Map { self.unchecked_ephemeron_hash_table_map() }

    #[inline(always)]
    pub unsafe fn epochMilliseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_epochMilliseconds_string()
    }

    #[inline(always)]
    pub unsafe fn epochNanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_epochNanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn equals_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_equals_string() }

    #[inline(always)]
    pub unsafe fn eraYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_eraYear_string() }

    #[inline(always)]
    pub unsafe fn era_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_era_string() }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_error_end_pos_symbol() }

    #[inline(always)]
    pub unsafe fn error_message_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_error_message_symbol() }

    #[inline(always)]
    pub unsafe fn error_script_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_error_script_symbol() }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_error_stack_data_map() }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_error_stack_symbol() }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_error_start_pos_symbol() }

    #[inline(always)]
    pub unsafe fn error_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_error_string() }

    #[inline(always)]
    pub unsafe fn error_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_error_to_string() }

    #[inline(always)]
    pub unsafe fn errors_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_errors_string() }

    #[inline(always)]
    pub unsafe fn eval_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_eval_string() }

    #[inline(always)]
    pub unsafe fn exceptZero_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_exceptZero_string() }

    #[inline(always)]
    pub unsafe fn exception(self) -> Tagged_ReadOnly_ExceptionHole { self.unchecked_exception() }

    #[inline(always)]
    pub unsafe fn exception_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_exception_string() }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_exclamation_mark_string()
    }

    #[inline(always)]
    pub unsafe fn exec_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_exec_string() }

    #[inline(always)]
    pub unsafe fn expand_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_expand_string() }

    #[inline(always)]
    pub unsafe fn exponentInteger_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_exponentInteger_string()
    }

    #[inline(always)]
    pub unsafe fn exponentMinusSign_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_exponentMinusSign_string()
    }

    #[inline(always)]
    pub unsafe fn exponentSeparator_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_exponentSeparator_string()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_map(self) -> Tagged_ReadOnly_Map { self.unchecked_external_map() }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn f_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_f_string() }

    #[inline(always)]
    pub unsafe fn fallback_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_fallback_string() }

    #[inline(always)]
    pub unsafe fn false_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_false_string() }

    #[inline(always)]
    pub unsafe fn false_value(self) -> Tagged_ReadOnly_False { self.unchecked_false_value() }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(self) -> Tagged_ReadOnly_Map { self.unchecked_feedback_metadata_map() }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(self) -> Tagged_ReadOnly_Map { self.unchecked_feedback_vector_map() }

    #[inline(always)]
    pub unsafe fn fields_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_fields_string() }

    #[inline(always)]
    pub unsafe fn firstDayOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_firstDayOfWeek_string()
    }

    #[inline(always)]
    pub unsafe fn firstDay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_firstDay_string() }

    #[inline(always)]
    pub unsafe fn first_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_first_string() }

    #[inline(always)]
    pub unsafe fn five_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_five_string() }

    #[inline(always)]
    pub unsafe fn fixed_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_fixed_cow_array_map() }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_fixed_double_array_map() }

    #[inline(always)]
    pub unsafe fn flags_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_flags_string() }

    #[inline(always)]
    pub unsafe fn floor_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_floor_string() }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_for_in_enumerator_holder_map()
    }

    #[inline(always)]
    pub unsafe fn foreign_map(self) -> Tagged_ReadOnly_Map { self.unchecked_foreign_map() }

    #[inline(always)]
    pub unsafe fn formatMatcher_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_formatMatcher_string()
    }

    #[inline(always)]
    pub unsafe fn format_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_format_string() }

    #[inline(always)]
    pub unsafe fn four_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_four_string() }

    #[inline(always)]
    pub unsafe fn fraction_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_fraction_string() }

    #[inline(always)]
    pub unsafe fn fractionalDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_fractionalDigits_string()
    }

    #[inline(always)]
    pub unsafe fn fractionalSecondDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_fractionalSecondDigits_string()
    }

    #[inline(always)]
    pub unsafe fn fractionalSecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_fractionalSecond_string()
    }

    #[inline(always)]
    pub unsafe fn free_space_map(self) -> Tagged_ReadOnly_Map { self.unchecked_free_space_map() }

    #[inline(always)]
    pub unsafe fn from_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_from_string() }

    #[inline(always)]
    pub unsafe fn frozen_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_frozen_symbol() }

    #[inline(always)]
    pub unsafe fn full_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_full_string() }

    #[inline(always)]
    pub unsafe fn function_native_code_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_function_native_code_string()
    }

    #[inline(always)]
    pub unsafe fn function_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_function_string() }

    #[inline(always)]
    pub unsafe fn function_template_info_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_function_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_function_template_rare_data_map()
    }

    #[inline(always)]
    pub unsafe fn function_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_function_to_string() }

    #[inline(always)]
    pub unsafe fn g_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_g_string() }

    #[inline(always)]
    pub unsafe fn getOffsetNanosecondsFor_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_getOffsetNanosecondsFor_string()
    }

    #[inline(always)]
    pub unsafe fn getOwnPropertyDescriptor_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_getOwnPropertyDescriptor_string()
    }

    #[inline(always)]
    pub unsafe fn getPossibleInstantsFor_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_getPossibleInstantsFor_string()
    }

    #[inline(always)]
    pub unsafe fn getPrototypeOf_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_getPrototypeOf_string()
    }

    #[inline(always)]
    pub unsafe fn getTimeZoneTransition_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_getTimeZoneTransition_string()
    }

    #[inline(always)]
    pub unsafe fn get_space_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_get_space_string() }

    #[inline(always)]
    pub unsafe fn get_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_get_string() }

    #[inline(always)]
    pub unsafe fn globalThis_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_globalThis_string() }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(self) -> Tagged_ReadOnly_Map { self.unchecked_global_dictionary_map() }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_global_property_cell_map() }

    #[inline(always)]
    pub unsafe fn global_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_global_string() }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        self.unchecked_global_this_binding_scope_info()
    }

    #[inline(always)]
    pub unsafe fn granularity_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_granularity_string() }

    #[inline(always)]
    pub unsafe fn grapheme_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_grapheme_string() }

    #[inline(always)]
    pub unsafe fn greater_than_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_greater_than_string()
    }

    #[inline(always)]
    pub unsafe fn group_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_group_string() }

    #[inline(always)]
    pub unsafe fn groups_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_groups_string() }

    #[inline(always)]
    pub unsafe fn growable_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_growable_string() }

    #[inline(always)]
    pub unsafe fn h11_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_h11_string() }

    #[inline(always)]
    pub unsafe fn h12_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_h12_string() }

    #[inline(always)]
    pub unsafe fn h23_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_h23_string() }

    #[inline(always)]
    pub unsafe fn h24_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_h24_string() }

    #[inline(always)]
    pub unsafe fn h_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_h_string() }

    #[inline(always)]
    pub unsafe fn halfCeil_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_halfCeil_string() }

    #[inline(always)]
    pub unsafe fn halfEven_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_halfEven_string() }

    #[inline(always)]
    pub unsafe fn halfExpand_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_halfExpand_string() }

    #[inline(always)]
    pub unsafe fn halfFloor_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_halfFloor_string() }

    #[inline(always)]
    pub unsafe fn halfTrunc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_halfTrunc_string() }

    #[inline(always)]
    pub unsafe fn hasIndices_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hasIndices_string() }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_has_instance_symbol() }

    #[inline(always)]
    pub unsafe fn has_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_has_string() }

    #[inline(always)]
    pub unsafe fn hash_seed(self) -> Tagged_ReadOnly_HashSeedWrapper { self.unchecked_hash_seed() }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(self) -> Tagged_ReadOnly_Map { self.unchecked_hash_seed_wrapper_map() }

    #[inline(always)]
    pub unsafe fn hash_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hash_string() }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(self) -> Tagged_ReadOnly_HashTableHole {
        self.unchecked_hash_table_hole_value()
    }

    #[inline(always)]
    pub unsafe fn hash_table_map(self) -> Tagged_ReadOnly_Map { self.unchecked_hash_table_map() }

    #[inline(always)]
    pub unsafe fn heap_number_map(self) -> Tagged_ReadOnly_Map { self.unchecked_heap_number_map() }

    #[inline(always)]
    pub unsafe fn hole_map(self) -> Tagged_ReadOnly_Map { self.unchecked_hole_map() }

    #[inline(always)]
    pub unsafe fn hole_nan_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_hole_nan_value() }

    #[inline(always)]
    pub unsafe fn hour12_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hour12_string() }

    #[inline(always)]
    pub unsafe fn hourCycle_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hourCycle_string() }

    #[inline(always)]
    pub unsafe fn hourCycles_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hourCycles_string() }

    #[inline(always)]
    pub unsafe fn hour_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hour_string() }

    #[inline(always)]
    pub unsafe fn hoursDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_hoursDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn hoursInDay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hoursInDay_string() }

    #[inline(always)]
    pub unsafe fn hours_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_hours_string() }

    #[inline(always)]
    pub unsafe fn i_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_i_string() }

    #[inline(always)]
    pub unsafe fn id_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_id_string() }

    #[inline(always)]
    pub unsafe fn ideo_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ideo_string() }

    #[inline(always)]
    pub unsafe fn ignoreCase_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ignoreCase_string() }

    #[inline(always)]
    pub unsafe fn ignorePunctuation_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_ignorePunctuation_string()
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_illegal_access_string()
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_illegal_argument_string()
    }

    #[inline(always)]
    pub unsafe fn immutable_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_immutable_string() }

    #[inline(always)]
    pub unsafe fn inLeapYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_inLeapYear_string() }

    #[inline(always)]
    pub unsafe fn index_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_index_string() }

    #[inline(always)]
    pub unsafe fn indices_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_indices_string() }

    #[inline(always)]
    pub unsafe fn infinity_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_infinity_string() }

    #[inline(always)]
    pub unsafe fn infinity_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_infinity_value() }

    #[inline(always)]
    pub unsafe fn input_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_input_string() }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_instance_members_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(self) -> Tagged_ReadOnly_Map { self.unchecked_instruction_stream_map() }

    #[inline(always)]
    pub unsafe fn integer_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_integer_string() }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_interceptor_info_map() }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_interpreter_data_map() }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_interpreter_trampoline_symbol()
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_intl_fallback_symbol() }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(self) -> Tagged_ReadOnly_Cell {
        self.unchecked_invalid_prototype_validity_cell()
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_ir_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn isExtensible_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_isExtensible_string()
    }

    #[inline(always)]
    pub unsafe fn isWordLike_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isWordLike_string() }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_is_concat_spreadable_symbol()
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_iso8601_string() }

    #[inline(always)]
    pub unsafe fn isoDay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoDay_string() }

    #[inline(always)]
    pub unsafe fn isoHour_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoHour_string() }

    #[inline(always)]
    pub unsafe fn isoMicrosecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_isoMicrosecond_string()
    }

    #[inline(always)]
    pub unsafe fn isoMillisecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_isoMillisecond_string()
    }

    #[inline(always)]
    pub unsafe fn isoMinute_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoMinute_string() }

    #[inline(always)]
    pub unsafe fn isoMonth_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoMonth_string() }

    #[inline(always)]
    pub unsafe fn isoNanosecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_isoNanosecond_string()
    }

    #[inline(always)]
    pub unsafe fn isoSecond_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoSecond_string() }

    #[inline(always)]
    pub unsafe fn isoYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_isoYear_string() }

    #[inline(always)]
    pub unsafe fn iterator_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_iterator_symbol() }

    #[inline(always)]
    pub unsafe fn j_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_j_string() }

    #[inline(always)]
    pub unsafe fn jsMemoryEstimate_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_jsMemoryEstimate_string()
    }

    #[inline(always)]
    pub unsafe fn jsMemoryRange_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_jsMemoryRange_string()
    }

    #[inline(always)]
    pub unsafe fn k_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_k_string() }

    #[inline(always)]
    pub unsafe fn kana_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_kana_string() }

    #[inline(always)]
    pub unsafe fn keys_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_keys_string() }

    #[inline(always)]
    pub unsafe fn l_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_l_string() }

    #[inline(always)]
    pub unsafe fn languageDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_languageDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn language_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_language_string() }

    #[inline(always)]
    pub unsafe fn largestUnit_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_largestUnit_string() }

    #[inline(always)]
    pub unsafe fn lastIndex_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_lastIndex_string() }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_last_chunk_handling_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_80_string() }

    #[inline(always)]
    pub unsafe fn latin1_81_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_81_string() }

    #[inline(always)]
    pub unsafe fn latin1_82_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_82_string() }

    #[inline(always)]
    pub unsafe fn latin1_83_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_83_string() }

    #[inline(always)]
    pub unsafe fn latin1_84_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_84_string() }

    #[inline(always)]
    pub unsafe fn latin1_85_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_85_string() }

    #[inline(always)]
    pub unsafe fn latin1_86_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_86_string() }

    #[inline(always)]
    pub unsafe fn latin1_87_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_87_string() }

    #[inline(always)]
    pub unsafe fn latin1_88_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_88_string() }

    #[inline(always)]
    pub unsafe fn latin1_89_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_89_string() }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8a_string() }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8b_string() }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8c_string() }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8d_string() }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8e_string() }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_8f_string() }

    #[inline(always)]
    pub unsafe fn latin1_90_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_90_string() }

    #[inline(always)]
    pub unsafe fn latin1_91_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_91_string() }

    #[inline(always)]
    pub unsafe fn latin1_92_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_92_string() }

    #[inline(always)]
    pub unsafe fn latin1_93_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_93_string() }

    #[inline(always)]
    pub unsafe fn latin1_94_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_94_string() }

    #[inline(always)]
    pub unsafe fn latin1_95_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_95_string() }

    #[inline(always)]
    pub unsafe fn latin1_96_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_96_string() }

    #[inline(always)]
    pub unsafe fn latin1_97_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_97_string() }

    #[inline(always)]
    pub unsafe fn latin1_98_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_98_string() }

    #[inline(always)]
    pub unsafe fn latin1_99_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_99_string() }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9a_string() }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9b_string() }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9c_string() }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9d_string() }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9e_string() }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_9f_string() }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a0_string() }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a1_string() }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a2_string() }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a3_string() }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a4_string() }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a5_string() }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a6_string() }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a7_string() }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a8_string() }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_a9_string() }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_aa_string() }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ab_string() }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ac_string() }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ad_string() }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ae_string() }

    #[inline(always)]
    pub unsafe fn latin1_af_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_af_string() }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b0_string() }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b1_string() }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b2_string() }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b3_string() }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b4_string() }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b5_string() }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b6_string() }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b7_string() }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b8_string() }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_b9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ba_string() }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_bb_string() }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_bc_string() }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_bd_string() }

    #[inline(always)]
    pub unsafe fn latin1_be_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_be_string() }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_bf_string() }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c0_string() }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c1_string() }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c2_string() }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c3_string() }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c4_string() }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c5_string() }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c6_string() }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c7_string() }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c8_string() }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_c9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ca_string() }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_cb_string() }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_cc_string() }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_cd_string() }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ce_string() }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_cf_string() }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d0_string() }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d1_string() }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d2_string() }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d3_string() }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d4_string() }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d5_string() }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d6_string() }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d7_string() }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d8_string() }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_d9_string() }

    #[inline(always)]
    pub unsafe fn latin1_da_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_da_string() }

    #[inline(always)]
    pub unsafe fn latin1_db_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_db_string() }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_dc_string() }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_dd_string() }

    #[inline(always)]
    pub unsafe fn latin1_de_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_de_string() }

    #[inline(always)]
    pub unsafe fn latin1_df_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_df_string() }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e0_string() }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e1_string() }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e2_string() }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e3_string() }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e4_string() }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e5_string() }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e6_string() }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e7_string() }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e8_string() }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_e9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ea_string() }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_eb_string() }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ec_string() }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ed_string() }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ee_string() }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ef_string() }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f0_string() }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f1_string() }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f2_string() }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f3_string() }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f4_string() }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f5_string() }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f6_string() }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f7_string() }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f8_string() }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_f9_string() }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_fa_string() }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_fb_string() }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_fc_string() }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_fd_string() }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_fe_string() }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_latin1_ff_string() }

    #[inline(always)]
    pub unsafe fn length_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_length_string() }

    #[inline(always)]
    pub unsafe fn lessPrecision_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_lessPrecision_string()
    }

    #[inline(always)]
    pub unsafe fn less_than_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_less_than_string() }

    #[inline(always)]
    pub unsafe fn let_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_let_string() }

    #[inline(always)]
    pub unsafe fn letter_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_letter_string() }

    #[inline(always)]
    pub unsafe fn line_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_line_string() }

    #[inline(always)]
    pub unsafe fn linear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_linear_string() }

    #[inline(always)]
    pub unsafe fn list_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_list_string() }

    #[inline(always)]
    pub unsafe fn literal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_literal_string() }

    #[inline(always)]
    pub unsafe fn load_handler1_map(self) -> Tagged_ReadOnly_Map { self.unchecked_load_handler1_map() }

    #[inline(always)]
    pub unsafe fn load_handler2_map(self) -> Tagged_ReadOnly_Map { self.unchecked_load_handler2_map() }

    #[inline(always)]
    pub unsafe fn load_handler3_map(self) -> Tagged_ReadOnly_Map { self.unchecked_load_handler3_map() }

    #[inline(always)]
    pub unsafe fn load_handler4_map(self) -> Tagged_ReadOnly_Map { self.unchecked_load_handler4_map() }

    #[inline(always)]
    pub unsafe fn load_handler5_map(self) -> Tagged_ReadOnly_Map { self.unchecked_load_handler5_map() }

    #[inline(always)]
    pub unsafe fn localeMatcher_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_localeMatcher_string()
    }

    #[inline(always)]
    pub unsafe fn locale_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_locale_string() }

    #[inline(always)]
    pub unsafe fn long_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_long_string() }

    #[inline(always)]
    pub unsafe fn loose_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_loose_string() }

    #[inline(always)]
    pub unsafe fn lower_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_lower_string() }

    #[inline(always)]
    pub unsafe fn ltr_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ltr_string() }

    #[inline(always)]
    pub unsafe fn m_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_m_string() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn many_closures_cell(self) -> Tagged_ReadOnly_FeedbackCell { self.unchecked_many_closures_cell() }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_many_closures_cell_map() }

    #[inline(always)]
    pub unsafe fn match_all_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_match_all_symbol() }

    #[inline(always)]
    pub unsafe fn match_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_match_symbol() }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_max_byte_length_string()
    }

    #[inline(always)]
    pub unsafe fn max_safe_integer(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_max_safe_integer() }

    #[inline(always)]
    pub unsafe fn max_uint_32(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_max_uint_32() }

    #[inline(always)]
    pub unsafe fn maximumFractionDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_maximumFractionDigits_string()
    }

    #[inline(always)]
    pub unsafe fn maximumSignificantDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_maximumSignificantDigits_string()
    }

    #[inline(always)]
    pub unsafe fn medium_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_medium_string() }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(self) -> Tagged_ReadOnly_Map { self.unchecked_mega_dom_handler_map() }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_mega_dom_symbol() }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_megamorphic_symbol() }

    #[inline(always)]
    pub unsafe fn mergeFields_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_mergeFields_string() }

    #[inline(always)]
    pub unsafe fn message_object_map(self) -> Tagged_ReadOnly_Map { self.unchecked_message_object_map() }

    #[inline(always)]
    pub unsafe fn message_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_message_string() }

    #[inline(always)]
    pub unsafe fn meta_map(self) -> Tagged_ReadOnly_Map { self.unchecked_meta_map() }

    #[inline(always)]
    pub unsafe fn meta_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_meta_string() }

    #[inline(always)]
    pub unsafe fn microsecond_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_microsecond_string() }

    #[inline(always)]
    pub unsafe fn microsecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_microsecondsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_microseconds_string()
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_millisecond_string() }

    #[inline(always)]
    pub unsafe fn millisecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_millisecondsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_milliseconds_string()
    }

    #[inline(always)]
    pub unsafe fn min2_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_min2_string() }

    #[inline(always)]
    pub unsafe fn minimalDays_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minimalDays_string() }

    #[inline(always)]
    pub unsafe fn minimumFractionDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_minimumFractionDigits_string()
    }

    #[inline(always)]
    pub unsafe fn minimumIntegerDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_minimumIntegerDigits_string()
    }

    #[inline(always)]
    pub unsafe fn minimumSignificantDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_minimumSignificantDigits_string()
    }

    #[inline(always)]
    pub unsafe fn minusSign_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minusSign_string() }

    #[inline(always)]
    pub unsafe fn minus_0(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minus_0() }

    #[inline(always)]
    pub unsafe fn minus_Infinity_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_minus_Infinity_string()
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_minus_infinity_value() }

    #[inline(always)]
    pub unsafe fn minus_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minus_string() }

    #[inline(always)]
    pub unsafe fn minus_zero_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_minus_zero_value() }

    #[inline(always)]
    pub unsafe fn minute_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minute_string() }

    #[inline(always)]
    pub unsafe fn minutesDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_minutesDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn minutes_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_minutes_string() }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(self) -> Tagged_ReadOnly_Map { self.unchecked_module_info_entry_map() }

    #[inline(always)]
    pub unsafe fn module_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_module_info_map() }

    #[inline(always)]
    pub unsafe fn module_request_map(self) -> Tagged_ReadOnly_Map { self.unchecked_module_request_map() }

    #[inline(always)]
    pub unsafe fn monthCode_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_monthCode_string() }

    #[inline(always)]
    pub unsafe fn monthDayFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_monthDayFromFields_string()
    }

    #[inline(always)]
    pub unsafe fn month_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_month_string() }

    #[inline(always)]
    pub unsafe fn monthsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_monthsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn monthsInYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_monthsInYear_string()
    }

    #[inline(always)]
    pub unsafe fn months_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_months_string() }

    #[inline(always)]
    pub unsafe fn morePrecision_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_morePrecision_string()
    }

    #[inline(always)]
    pub unsafe fn multiline_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_multiline_string() }

    #[inline(always)]
    pub unsafe fn n_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_n_string() }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(self) -> Tagged_ReadOnly_Map { self.unchecked_name_dictionary_map() }

    #[inline(always)]
    pub unsafe fn name_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_name_string() }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_name_to_index_hash_table_map()
    }

    #[inline(always)]
    pub unsafe fn nan_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_nan_string() }

    #[inline(always)]
    pub unsafe fn nan_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_nan_value() }

    #[inline(always)]
    pub unsafe fn nanosecond_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_nanosecond_string() }

    #[inline(always)]
    pub unsafe fn nanosecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_nanosecondsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_nanoseconds_string() }

    #[inline(always)]
    pub unsafe fn narrowSymbol_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_narrowSymbol_string()
    }

    #[inline(always)]
    pub unsafe fn narrow_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_narrow_string() }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_native_context_index_symbol()
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(self) -> Tagged_ReadOnly_ScopeInfo { self.unchecked_native_scope_info() }

    #[inline(always)]
    pub unsafe fn native_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_native_string() }

    #[inline(always)]
    pub unsafe fn negative_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_negative_string() }

    #[inline(always)]
    pub unsafe fn never_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_never_string() }

    #[inline(always)]
    pub unsafe fn next_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_next_string() }

    #[inline(always)]
    pub unsafe fn nine_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_nine_string() }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_no_closures_cell_map() }

    #[inline(always)]
    pub unsafe fn none_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_none_string() }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_nonextensible_symbol() }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(self) -> Tagged_ReadOnly_InterceptorInfo {
        self.unchecked_noop_indexed_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(self) -> Tagged_ReadOnly_InterceptorInfo {
        self.unchecked_noop_named_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn normal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_normal_string() }

    #[inline(always)]
    pub unsafe fn not_equal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_not_equal_string() }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_not_mapped_symbol() }

    #[inline(always)]
    pub unsafe fn notation_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_notation_string() }

    #[inline(always)]
    pub unsafe fn null_map(self) -> Tagged_ReadOnly_Map { self.unchecked_null_map() }

    #[inline(always)]
    pub unsafe fn null_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_null_string() }

    #[inline(always)]
    pub unsafe fn null_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_null_to_string() }

    #[inline(always)]
    pub unsafe fn null_value(self) -> Tagged_ReadOnly_Null { self.unchecked_null_value() }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(self) -> Tagged_ReadOnly_Map { self.unchecked_number_dictionary_map() }

    #[inline(always)]
    pub unsafe fn number_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_number_string() }

    #[inline(always)]
    pub unsafe fn number_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_number_to_string() }

    #[inline(always)]
    pub unsafe fn numberingSystem_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_numberingSystem_string()
    }

    #[inline(always)]
    pub unsafe fn numberingSystems_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_numberingSystems_string()
    }

    #[inline(always)]
    pub unsafe fn numeric_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_numeric_string() }

    #[inline(always)]
    pub unsafe fn o_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_o_string() }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_object_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn object_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_object_string() }

    #[inline(always)]
    pub unsafe fn object_template_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_object_template_info_map() }

    #[inline(always)]
    pub unsafe fn object_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_object_to_string() }

    #[inline(always)]
    pub unsafe fn offsetNanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_offsetNanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn offset_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_offset_string() }

    #[inline(always)]
    pub unsafe fn ok_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ok_string() }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_on_heap_basic_block_profiler_data_map()
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_one_closure_cell_map() }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(self) -> Tagged_ReadOnly_Map { self.unchecked_one_pointer_filler_map() }

    #[inline(always)]
    pub unsafe fn one_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_one_string() }

    #[inline(always)]
    pub unsafe fn open_brace_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_open_brace_string() }

    #[inline(always)]
    pub unsafe fn open_bracket_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_open_bracket_string()
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_open_parenthesis_string()
    }

    #[inline(always)]
    pub unsafe fn optimized_out(self) -> Tagged_ReadOnly_OptimizedOut { self.unchecked_optimized_out() }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(self) -> Tagged_ReadOnly_Map { self.unchecked_ordered_hash_map_map() }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(self) -> Tagged_ReadOnly_Map { self.unchecked_ordered_hash_set_map() }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ordinal_string() }

    #[inline(always)]
    pub unsafe fn other_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_other_string() }

    #[inline(always)]
    pub unsafe fn overflow_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_overflow_string() }

    #[inline(always)]
    pub unsafe fn ownKeys_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_ownKeys_string() }

    #[inline(always)]
    pub unsafe fn p_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_p_string() }

    #[inline(always)]
    pub unsafe fn percentSign_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_percentSign_string() }

    #[inline(always)]
    pub unsafe fn percent_sign_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_percent_sign_string()
    }

    #[inline(always)]
    pub unsafe fn percent_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_percent_string() }

    #[inline(always)]
    pub unsafe fn pipe_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_pipe_string() }

    #[inline(always)]
    pub unsafe fn plainDate_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_plainDate_string() }

    #[inline(always)]
    pub unsafe fn plainTime_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_plainTime_string() }

    #[inline(always)]
    pub unsafe fn plusSign_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_plusSign_string() }

    #[inline(always)]
    pub unsafe fn plus_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_plus_string() }

    #[inline(always)]
    pub unsafe fn position_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_position_string() }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(self) -> Tagged_ReadOnly_FixedArray {
        self.unchecked_preallocated_number_string_table()
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_preparse_data_map() }

    #[inline(always)]
    pub unsafe fn preventExtensions_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_preventExtensions_string()
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_private_constructor_string()
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_promise_awaited_by_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(self) -> Tagged_ReadOnly_Map { self.unchecked_promise_capability_map() }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_promise_debug_message_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_promise_forwarding_handler_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_promise_fulfill_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_promise_handled_by_symbol()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn promise_hole_value(self) -> Tagged_ReadOnly_PromiseHole { self.unchecked_promise_hole_value() }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(self) -> Tagged_ReadOnly_Map { self.unchecked_promise_reaction_map() }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_promise_reject_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_promise_resolve_thenable_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_promise_string() }

    #[inline(always)]
    pub unsafe fn property_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_property_array_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn property_cell_hole_value(self) -> Tagged_ReadOnly_PropertyCellHole {
        self.unchecked_property_cell_hole_value()
    }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_property_descriptor_object_map()
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_protected_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_protected_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn proto_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_proto_string() }

    #[inline(always)]
    pub unsafe fn prototype_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_prototype_info_map() }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_prototype_shared_closure_info_map()
    }

    #[inline(always)]
    pub unsafe fn prototype_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_prototype_string() }

    #[inline(always)]
    pub unsafe fn proxy_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_proxy_string() }

    #[inline(always)]
    pub unsafe fn q_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_q_string() }

    #[inline(always)]
    pub unsafe fn quarter_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_quarter_string() }

    #[inline(always)]
    pub unsafe fn query_colon_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_query_colon_string() }

    #[inline(always)]
    pub unsafe fn question_mark_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_question_mark_string()
    }

    #[inline(always)]
    pub unsafe fn r_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_r_string() }

    #[inline(always)]
    pub unsafe fn raw_json_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_raw_json_string() }

    #[inline(always)]
    pub unsafe fn raw_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_raw_string() }

    #[inline(always)]
    pub unsafe fn read_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_read_string() }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_regexp_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(self) -> Tagged_ReadOnly_Map { self.unchecked_regexp_data_wrapper_map() }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_regexp_match_info_map() }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_regexp_result_regexp_input_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_regexp_result_regexp_last_index_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_regexp_to_string() }

    #[inline(always)]
    pub unsafe fn region_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_region_string() }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_registered_symbol_table_map()
    }

    #[inline(always)]
    pub unsafe fn reject_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_reject_string() }

    #[inline(always)]
    pub unsafe fn relatedYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_relatedYear_string() }

    #[inline(always)]
    pub unsafe fn relativeTo_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_relativeTo_string() }

    #[inline(always)]
    pub unsafe fn replace_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_replace_symbol() }

    #[inline(always)]
    pub unsafe fn resizable_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_resizable_string() }

    #[inline(always)]
    pub unsafe fn resolve_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_resolve_string() }

    #[inline(always)]
    pub unsafe fn return_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_return_string() }

    #[inline(always)]
    pub unsafe fn revoke_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_revoke_string() }

    #[inline(always)]
    pub unsafe fn roundingIncrement_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_roundingIncrement_string()
    }

    #[inline(always)]
    pub unsafe fn roundingMode_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_roundingMode_string()
    }

    #[inline(always)]
    pub unsafe fn roundingPriority_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_roundingPriority_string()
    }

    #[inline(always)]
    pub unsafe fn rtl_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_rtl_string() }

    #[inline(always)]
    pub unsafe fn s_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_s_string() }

    #[inline(always)]
    pub unsafe fn scientific_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_scientific_string() }

    #[inline(always)]
    pub unsafe fn scope_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_scope_info_map() }

    #[inline(always)]
    pub unsafe fn script_context_table_map(self) -> Tagged_ReadOnly_Map { self.unchecked_script_context_table_map() }

    #[inline(always)]
    pub unsafe fn script_map(self) -> Tagged_ReadOnly_Map { self.unchecked_script_map() }

    #[inline(always)]
    pub unsafe fn script_or_module_map(self) -> Tagged_ReadOnly_Map { self.unchecked_script_or_module_map() }

    #[inline(always)]
    pub unsafe fn script_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_script_string() }

    #[inline(always)]
    pub unsafe fn sealed_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_sealed_symbol() }

    #[inline(always)]
    pub unsafe fn search_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_search_symbol() }

    #[inline(always)]
    pub unsafe fn second_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_second_string() }

    #[inline(always)]
    pub unsafe fn secondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_secondsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn seconds_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_seconds_string() }

    #[inline(always)]
    pub unsafe fn segment_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_segment_string() }

    #[inline(always)]
    pub unsafe fn self_reference_marker(self) -> Tagged_ReadOnly_SelfReferenceMarker {
        self.unchecked_self_reference_marker()
    }

    #[inline(always)]
    pub unsafe fn semicolon_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_semicolon_string() }

    #[inline(always)]
    pub unsafe fn sensitivity_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sensitivity_string() }

    #[inline(always)]
    pub unsafe fn sentence_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sentence_string() }

    #[inline(always)]
    pub unsafe fn sep_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sep_string() }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_seq_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_seq_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn setPrototypeOf_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_setPrototypeOf_string()
    }

    #[inline(always)]
    pub unsafe fn set_space_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_set_space_string() }

    #[inline(always)]
    pub unsafe fn set_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_set_string() }

    #[inline(always)]
    pub unsafe fn seven_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_seven_string() }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        self.unchecked_shadow_realm_scope_info()
    }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_shared_function_info_map() }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_function_info_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_seq_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_seq_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_shared_string() }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_shared_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn short_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_short_string() }

    #[inline(always)]
    pub unsafe fn signDisplay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_signDisplay_string() }

    #[inline(always)]
    pub unsafe fn sign_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sign_string() }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_simple_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_simple_number_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_single_quote_string()
    }

    #[inline(always)]
    pub unsafe fn six_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_six_string() }

    #[inline(always)]
    pub unsafe fn size_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_size_string() }

    #[inline(always)]
    pub unsafe fn slash_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_slash_string() }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_sliced_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_sliced_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_sloppy_arguments_elements_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_small_ordered_hash_map_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_small_ordered_hash_set_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_small_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn smallestUnit_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_smallestUnit_string()
    }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_smi_max_value_plus_one() }

    #[inline(always)]
    pub unsafe fn smi_min_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_smi_min_value() }

    #[inline(always)]
    pub unsafe fn sort_state_map(self) -> Tagged_ReadOnly_Map { self.unchecked_sort_state_map() }

    #[inline(always)]
    pub unsafe fn sourceText_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sourceText_string() }

    #[inline(always)]
    pub unsafe fn source_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_source_string() }

    #[inline(always)]
    pub unsafe fn source_text_module_map(self) -> Tagged_ReadOnly_Map { self.unchecked_source_text_module_map() }

    #[inline(always)]
    pub unsafe fn space_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_space_string() }

    #[inline(always)]
    pub unsafe fn species_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_species_symbol() }

    #[inline(always)]
    pub unsafe fn split_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_split_symbol() }

    #[inline(always)]
    pub unsafe fn stackTraceLimit_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_stackTraceLimit_string()
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_stack_frame_info_map() }

    #[inline(always)]
    pub unsafe fn stack_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_stack_string() }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_stack_trace_info_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn stale_register(self) -> Tagged_ReadOnly_StaleRegister { self.unchecked_stale_register() }

    #[inline(always)]
    pub unsafe fn standard_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_standard_string() }

    #[inline(always)]
    pub unsafe fn startRange_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_startRange_string() }

    #[inline(always)]
    pub unsafe fn static_initializer_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_static_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn sticky_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_sticky_string() }

    #[inline(always)]
    pub unsafe fn store_handler0_map(self) -> Tagged_ReadOnly_Map { self.unchecked_store_handler0_map() }

    #[inline(always)]
    pub unsafe fn store_handler1_map(self) -> Tagged_ReadOnly_Map { self.unchecked_store_handler1_map() }

    #[inline(always)]
    pub unsafe fn store_handler2_map(self) -> Tagged_ReadOnly_Map { self.unchecked_store_handler2_map() }

    #[inline(always)]
    pub unsafe fn store_handler3_map(self) -> Tagged_ReadOnly_Map { self.unchecked_store_handler3_map() }

    #[inline(always)]
    pub unsafe fn strict_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_strict_string() }

    #[inline(always)]
    pub unsafe fn string_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_string_string() }

    #[inline(always)]
    pub unsafe fn string_to_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_string_to_string() }

    #[inline(always)]
    pub unsafe fn stripIfInteger_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_stripIfInteger_string()
    }

    #[inline(always)]
    pub unsafe fn style_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_style_string() }

    #[inline(always)]
    pub unsafe fn suppressed_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_suppressed_string() }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(self) -> Tagged_ReadOnly_Map { self.unchecked_swiss_name_dictionary_map() }

    #[inline(always)]
    pub unsafe fn symbol_map(self) -> Tagged_ReadOnly_Map { self.unchecked_symbol_map() }

    #[inline(always)]
    pub unsafe fn symbol_species_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_symbol_species_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_symbol_string() }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(self) -> Tagged_ReadOnly_Map { self.unchecked_synthetic_module_map() }

    #[inline(always)]
    pub unsafe fn t_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_t_string() }

    #[inline(always)]
    pub unsafe fn target_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_target_string() }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(self) -> Tagged_ReadOnly_TdzHole { self.unchecked_tdz_hole_value() }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_template_literal_function_literal_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_template_literal_slot_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_template_object_description_map()
    }

    #[inline(always)]
    pub unsafe fn term_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_term_string() }

    #[inline(always)]
    pub unsafe fn termination_exception(self) -> Tagged_ReadOnly_TerminationException {
        self.unchecked_termination_exception()
    }

    #[inline(always)]
    pub unsafe fn textInfo_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_textInfo_string() }

    #[inline(always)]
    pub unsafe fn the_hole_value(self) -> Tagged_ReadOnly_TheHole { self.unchecked_the_hole_value() }

    #[inline(always)]
    pub unsafe fn then_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_then_string() }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_thin_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(self) -> Tagged_ReadOnly_Map { self.unchecked_thin_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn this_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_this_string() }

    #[inline(always)]
    pub unsafe fn three_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_three_string() }

    #[inline(always)]
    pub unsafe fn throw_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_throw_string() }

    #[inline(always)]
    pub unsafe fn tilde_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_tilde_string() }

    #[inline(always)]
    pub unsafe fn timeStyle_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_timeStyle_string() }

    #[inline(always)]
    pub unsafe fn timeZoneId_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_timeZoneId_string() }

    #[inline(always)]
    pub unsafe fn timeZoneName_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_timeZoneName_string()
    }

    #[inline(always)]
    pub unsafe fn timeZone_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_timeZone_string() }

    #[inline(always)]
    pub unsafe fn timeZones_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_timeZones_string() }

    #[inline(always)]
    pub unsafe fn timed_out_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_timed_out_string() }

    #[inline(always)]
    pub unsafe fn toJSON_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_toJSON_string() }

    #[inline(always)]
    pub unsafe fn toString_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_toString_string() }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_to_primitive_symbol() }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_to_string_tag_symbol() }

    #[inline(always)]
    pub unsafe fn total_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_total_string() }

    #[inline(always)]
    pub unsafe fn trailingZeroDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_trailingZeroDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_transition_array_map() }

    #[inline(always)]
    pub unsafe fn true_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_true_string() }

    #[inline(always)]
    pub unsafe fn true_value(self) -> Tagged_ReadOnly_True { self.unchecked_true_value() }

    #[inline(always)]
    pub unsafe fn trunc_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_trunc_string() }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_trusted_byte_array_map() }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_trusted_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(self) -> Tagged_ReadOnly_Map { self.unchecked_trusted_foreign_map() }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_trusted_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(self) -> Tagged_ReadOnly_Map { self.unchecked_tuple2_map() }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(self) -> Tagged_ReadOnly_Map { self.unchecked_turbofan_bitset_type_map() }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turbofan_heap_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turbofan_other_number_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(self) -> Tagged_ReadOnly_Map { self.unchecked_turbofan_range_type_map() }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(self) -> Tagged_ReadOnly_Map { self.unchecked_turbofan_union_type_map() }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_float64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_float64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_word32range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_word32set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_word64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_turboshaft_word64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_two_digit_string() }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(self) -> Tagged_ReadOnly_Map { self.unchecked_two_pointer_filler_map() }

    #[inline(always)]
    pub unsafe fn two_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_two_string() }

    #[inline(always)]
    pub unsafe fn type_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_type_string() }

    #[inline(always)]
    pub unsafe fn u_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_u_string() }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncached_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncached_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn unchecked_A_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kA_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_AggregateError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kAggregateError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Arguments_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kArguments_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ArrayIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kArrayIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kArray_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_B_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kB_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_BigInt64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kBigInt64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_BigInt_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kBigInt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_BigUint64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kBigUint64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Boolean_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kBoolean_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_C_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_CompileError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kCompileError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_D_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Date_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kDate_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Deferred_Module_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kDeferred_Module_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_E_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kE_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Error_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_EvalError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kEvalError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_F_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kF_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_FinalizationRegistry_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFinalizationRegistry_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Float16Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFloat16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Float32Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFloat32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Float64Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFloat64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Function_prototype_apply_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFunction_prototype_apply_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Function_prototype_call_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFunction_prototype_call_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Function_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kFunction_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_G_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kG_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Generator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kGenerator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_H_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kH_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_I_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kI_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Infinity_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kInfinity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Int16Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kInt16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Int32Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kInt32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Int8Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kInt8Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Invalid_Date_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kInvalid_Date_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Iterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_J_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kJ_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_K_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kK_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_L_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kL_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_LinkError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kLinkError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_M_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kM_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_MapIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kMapIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Map_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kMap_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Module_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kModule_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_NFC_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNFC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_NFD_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNFD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_NFKC_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNFKC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_NFKD_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNFKD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_N_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kN_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_NaN_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNaN_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Number_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kNumber_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_O_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kO_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Object_prototype_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kObject_prototype_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Object_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kObject_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_P_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kP_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Promise_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kPromise_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Proxy_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kProxy_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Q_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kQ_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_R_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kR_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_RangeError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kRangeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ReferenceError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kReferenceError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ReflectGet_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kReflectGet_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ReflectHas_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kReflectHas_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_RegExp_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kRegExp_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ResizableArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kResizableArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_RuntimeError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kRuntimeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_S_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kS_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Script_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kScript_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_SegmentIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSegmentIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Segments_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSegments_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_SetIterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSetIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Set_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kSet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ShadowRealm_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kShadowRealm_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_SharedArrayBuffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSharedArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_String_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kString_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_SuppressedError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSuppressedError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_SuspendError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSuspendError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_iterator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSymbol_iterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_match_all_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSymbol_match_all_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_replace_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSymbol_replace_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_species_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSymbol_species_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_split_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSymbol_split_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Symbol_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kSymbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_SyntaxError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kSyntaxError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_T_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kT_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_TypeError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kTypeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_TypedArrayLength_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kTypedArrayLength_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_URIError_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kURIError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_UTC_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kUTC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_U_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kU_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Uint16Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kUint16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Uint32Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kUint32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Uint8Array_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kUint8Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_Uint8ClampedArray_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kUint8ClampedArray_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_V_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kV_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_W_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kW_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_WeakMap_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kWeakMap_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_WeakRef_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kWeakRef_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_WeakSet_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kWeakSet_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_WebAssemblyException_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kWebAssemblyException_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_WebAssemblyModule_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kWebAssemblyModule_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_X_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kX_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Y_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kY_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_Z_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kZ_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ka_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_access_check_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAccessCheckInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAccessorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_pair_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAccessorPairMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accounting_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kaccounting_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_add_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kadd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_adoptText_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kadoptText_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_aliased_arguments_entry_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAliasedArgumentsEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_allocation_site_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAllocationSiteMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_alphabet_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kalphabet_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_always_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kalways_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ampersand_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kampersand_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_anonymous_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kanonymous_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_apply_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kapply_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_approximatelySign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kapproximatelySign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_marker(self) -> Tagged_ReadOnly_ArgumentsMarker {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ArgumentsMarker>(self.object_at(root_index::kArgumentsMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::karguments_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::karguments_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kArrayBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_wasm_memory_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::karray_buffer_wasm_memory_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_list_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::karray_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_as_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ack_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_ack_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bel_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_bel_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bs_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_bs_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_can_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_can_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_cr_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_cr_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_dc1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_dc2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_dc3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_dc4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_del_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_del_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dle_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_dle_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_em_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_em_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_enq_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_enq_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_eot_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_eot_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_esc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_esc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etb_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_etb_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etx_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_etx_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ff_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_ff_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_fs_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_fs_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_gs_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_gs_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ht_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_ht_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_lf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_lf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nak_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_nak_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nul_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_nul_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_rs_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_rs_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_si_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_si_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_so_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_so_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_soh_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_soh_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_stx_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_stx_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_sub_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_sub_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_syn_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_syn_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_us_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_us_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_vt_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kascii_vt_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_assert_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kassert_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_asterisk_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kasterisk_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_dispose_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kasync_dispose_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_generator_request_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAsyncGeneratorRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_iterator_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kasync_iterator_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_resume_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAsyncResumeTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kasync_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_at_sign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kat_sign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_atom_regexp_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kAtomRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_auto_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kauto_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_backslash_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbackslash_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_backtick_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbacktick_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_baseName_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbaseName_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_basic_block_counters_marker(self) -> Tagged_1340 {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<BasicBlockCountersMarker>(
            self.object_at(root_index::kBasicBlockCountersMarker),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBigIntMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kbigint_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bind_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kbind_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_blank_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kblank_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBooleanMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kboolean_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kboolean_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bound__string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kbound__string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_breakType_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbreakType_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBreakPointInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBreakPointMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_buffer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kbuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_length_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbyte_length_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_offset_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kbyte_offset_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBytecodeArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_wrapper_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kBytecodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendarId_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcalendarId_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendarName_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcalendarName_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcalendar_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendars_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcalendars_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCallSiteInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kcall_site_info_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callable_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCallableTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callback_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCallbackTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callee_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcallee_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caller_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcaller_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cardinal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcardinal_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_caret_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcaret_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caseFirst_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcaseFirst_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cause_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcause_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ceil_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kceil_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_character_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcharacter_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_boilerplate_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kClassBoilerplateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_fields_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kclass_fields_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kClassPositionsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kclass_positions_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_brace_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kclose_brace_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_bracket_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kclose_bracket_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_parenthesis_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kclose_parenthesis_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_closure_feedback_cell_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kClosureFeedbackCellArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCodeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcode_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_wrapper_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collation_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcollation_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_collations_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcollations_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_colon_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcolon_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_column_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcolumn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_comma_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kcomma_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compactDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcompactDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcompact_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compare_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcompare_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_computed_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcomputed_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_configurable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconfigurable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_conjunction_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconjunction_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kConsOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kConsTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_console_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconsole_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_constrain_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconstrain_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_construct_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconstruct_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_constructor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kconstructor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_context_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kContextCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_coverage_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCoverageInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_gc_managed_base_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCppGCManagedBaseMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_heap_external_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kCppHeapExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currencyDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcurrencyDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_currencySign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcurrencySign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcurrency_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_current_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kcurrent_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dateAdd_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdateAdd_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dateFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdateFromFields_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dateStyle_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdateStyle_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dateTimeField_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdateTimeField_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dateUntil_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdateUntil_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdate_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dayOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdayOfWeek_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dayOfYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdayOfYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dayPeriod_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdayPeriod_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kday_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_daysDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdaysDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_daysInMonth_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdaysInMonth_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_daysInWeek_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdaysInWeek_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_daysInYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdaysInYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdays_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kDebugInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_script_scope_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kDebugScriptScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_decimal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdecimal_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_default_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdefault_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_defer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdefer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_defineProperty_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdefineProperty_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_deleteProperty_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdeleteProperty_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_descriptor_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kDescriptorArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdetached_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kdetached_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dialect_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdialect_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dictionary_template_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kDictionaryTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_digital_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdigital_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_direction_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdirection_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_disambiguation_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdisambiguation_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_disjunction_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdisjunction_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dispose_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kdispose_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disposed_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdisposed_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dollar_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdollar_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_done_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dotAll_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdotAll_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_brand_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_brand_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_catch_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_catch_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_default_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_default_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_for_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_for_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_generator_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_generator_object_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_home_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_home_object_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_new_target_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_new_target_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_repl_result_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_repl_result_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_result_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_result_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_static_home_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_static_home_object_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kdot_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_switch_tag_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_switch_tag_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_this_function_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdot_this_function_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_quotes_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kdouble_quotes_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_string_cache_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kDoubleStringCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ke_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eight_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::keight_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_element_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kelement_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_elements_transition_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kelements_transition_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_embedder_data_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kEmbedderDataArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_array_boilerplate_description(self) -> Tagged_eaed {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ArrayBoilerplateDescription>(
            self.object_at(root_index::kEmptyArrayBoilerplateDescription),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_array_list(self) -> Tagged_ReadOnly_ArrayList {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ArrayList>(self.object_at(root_index::kEmptyArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_byte_array(self) -> Tagged_ReadOnly_ByteArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ByteArray>(self.object_at(root_index::kEmptyByteArray))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_closure_feedback_cell_array(self) -> Tagged_ad52 {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ClosureFeedbackCellArray>(
            self.object_at(root_index::kEmptyClosureFeedbackCellArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_descriptor_array(self) -> Tagged_ReadOnly_DescriptorArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<DescriptorArray>(
            self.object_at(root_index::kEmptyDescriptorArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_enum_cache(self) -> Tagged_ReadOnly_EnumCache {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<EnumCache>(self.object_at(root_index::kEmptyEnumCache))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_feedback_metadata(self) -> Tagged_ReadOnly_FeedbackMetadata {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<FeedbackMetadata>(
            self.object_at(root_index::kEmptyFeedbackMetadata),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_fixed_array(self) -> Tagged_ReadOnly_FixedArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<FixedArray>(self.object_at(root_index::kEmptyFixedArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_function_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ScopeInfo>(self.object_at(root_index::kEmptyFunctionScopeInfo))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_object_boilerplate_description(self) -> Tagged_ba1b {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ObjectBoilerplateDescription>(
            self.object_at(root_index::kEmptyObjectBoilerplateDescription),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_map(self) -> Tagged_ReadOnly_OrderedHashMap {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<OrderedHashMap>(
            self.object_at(root_index::kEmptyOrderedHashMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_set(self) -> Tagged_ReadOnly_OrderedHashSet {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<OrderedHashSet>(
            self.object_at(root_index::kEmptyOrderedHashSet),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_property_dictionary(self) -> Tagged_ReadOnly_OrderedNameDictionary {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<OrderedNameDictionary>(
            self.object_at(root_index::kEmptyOrderedPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_array(self) -> Tagged_ReadOnly_PropertyArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<PropertyArray>(self.object_at(root_index::kEmptyPropertyArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_dictionary(self) -> Tagged_ReadOnly_NameDictionary {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<NameDictionary>(
            self.object_at(root_index::kEmptyPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ScopeInfo>(self.object_at(root_index::kEmptyScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_slow_element_dictionary(self) -> Tagged_ReadOnly_NumberDictionary {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<NumberDictionary>(
            self.object_at(root_index::kEmptySlowElementDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kempty_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_swiss_property_dictionary(self) -> Tagged_ReadOnly_SwissNameDictionary {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<SwissNameDictionary>(
            self.object_at(root_index::kEmptySwissPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_symbol_table(self) -> Tagged_ReadOnly_RegisteredSymbolTable {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<RegisteredSymbolTable>(
            self.object_at(root_index::kEmptySymbolTable),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_array_list(self) -> Tagged_ReadOnly_WeakArrayList {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<WeakArrayList>(self.object_at(root_index::kEmptyWeakArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_fixed_array(self) -> Tagged_ReadOnly_WeakFixedArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<WeakFixedArray>(
            self.object_at(root_index::kEmptyWeakFixedArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_endRange_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kendRange_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_engineering_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kengineering_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_enum_cache_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kEnumCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enumerable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kenumerable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ephemeron_hash_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kEphemeronHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epochMilliseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kepochMilliseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_epochNanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kepochNanoseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_equals_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kequals_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eraYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::keraYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kera_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_end_pos_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kerror_end_pos_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_message_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kerror_message_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_script_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kerror_script_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kErrorStackDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kerror_stack_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_start_pos_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kerror_start_pos_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kerror_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kerror_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_errors_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kerrors_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::keval_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exceptZero_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexceptZero_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception(self) -> Tagged_ReadOnly_ExceptionHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ExceptionHole>(self.object_at(root_index::kException))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexception_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exclamation_mark_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexclamation_mark_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exec_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kexec_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_expand_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kexpand_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponentInteger_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexponentInteger_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponentMinusSign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexponentMinusSign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponentSeparator_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kexponentSeparator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kExternalInternalizedOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kExternalInternalizedTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fallback_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfallback_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfalse_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_value(self) -> Tagged_ReadOnly_False {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<False>(self.object_at(root_index::kFalseValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_metadata_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFeedbackMetadataArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_vector_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFeedbackVectorMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fields_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_firstDayOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfirstDayOfWeek_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_firstDay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfirstDay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfirst_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_five_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfive_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_cow_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFixedCOWArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_double_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFixedDoubleArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_flags_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kflags_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_floor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfloor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_for_in_enumerator_holder_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kForInEnumeratorHolderMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_foreign_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_formatMatcher_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kformatMatcher_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kformat_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_four_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfour_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fraction_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfraction_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractionalDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfractionalDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractionalSecondDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfractionalSecondDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractionalSecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfractionalSecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_free_space_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFreeSpaceMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_from_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfrom_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_frozen_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kfrozen_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_full_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kfull_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_native_code_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfunction_native_code_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfunction_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFunctionTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_rare_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kFunctionTemplateRareDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kfunction_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kg_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_getOffsetNanosecondsFor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgetOffsetNanosecondsFor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_getOwnPropertyDescriptor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgetOwnPropertyDescriptor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_getPossibleInstantsFor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgetPossibleInstantsFor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_getPrototypeOf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgetPrototypeOf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_getTimeZoneTransition_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgetTimeZoneTransition_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_space_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kget_space_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kget_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_globalThis_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kglobalThis_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kGlobalDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_property_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kGlobalPropertyCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kglobal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_binding_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ScopeInfo>(
            self.object_at(root_index::kGlobalThisBindingScopeInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_granularity_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgranularity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_grapheme_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgrapheme_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_greater_than_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgreater_than_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_group_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kgroup_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_groups_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kgroups_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_growable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kgrowable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h11_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kh11_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h12_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kh12_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h23_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kh23_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h24_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kh24_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kh_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_halfCeil_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khalfCeil_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_halfEven_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khalfEven_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_halfExpand_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khalfExpand_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_halfFloor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khalfFloor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_halfTrunc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khalfTrunc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hasIndices_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khasIndices_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_instance_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::khas_instance_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::khas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed(self) -> Tagged_ReadOnly_HashSeedWrapper {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HashSeedWrapper>(self.object_at(root_index::kHashSeed))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed_wrapper_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kHashSeedWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::khash_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_hole_value(self) -> Tagged_ReadOnly_HashTableHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HashTableHole>(self.object_at(root_index::kHashTableHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_heap_number_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kHeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kHoleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_nan_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kHoleNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour12_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::khour12_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hourCycle_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khourCycle_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hourCycles_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khourCycles_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::khour_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hoursDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khoursDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hoursInDay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::khoursInDay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::khours_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ki_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_id_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kid_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ideo_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kideo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignoreCase_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kignoreCase_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignorePunctuation_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kignorePunctuation_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_access_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::killegal_access_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_argument_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::killegal_argument_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_immutable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kimmutable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_inLeapYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kinLeapYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_index_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kindex_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_indices_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kindices_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kinfinity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kInfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_input_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kinput_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_instance_members_initializer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kinstance_members_initializer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_instruction_stream_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kInstructionStreamMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_integer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kinteger_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_interceptor_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kInterceptorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kInternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kInternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kInterpreterDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_trampoline_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kinterpreter_trampoline_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_intl_fallback_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kintl_fallback_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_prototype_validity_cell(self) -> Tagged_ReadOnly_Cell {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Cell>(
            self.object_at(root_index::kInvalidPrototypeValidityCell),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ir_regexp_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kIrRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_isExtensible_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisExtensible_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isWordLike_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisWordLike_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_concat_spreadable_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kis_concat_spreadable_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso8601_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kiso8601_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoDay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kisoDay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoHour_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoHour_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoMicrosecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoMicrosecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoMillisecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoMillisecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoMinute_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoMinute_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoMonth_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoMonth_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoNanosecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoNanosecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoSecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoSecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_isoYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kisoYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kiterator_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kj_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_jsMemoryEstimate_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kjsMemoryEstimate_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_jsMemoryRange_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kjsMemoryRange_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kk_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_kana_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kkana_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_keys_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kkeys_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kl_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_languageDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klanguageDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klanguage_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_largestUnit_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klargestUnit_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_lastIndex_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klastIndex_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_chunk_handling_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klast_chunk_handling_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_80_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_80_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_81_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_81_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_82_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_82_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_83_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_83_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_84_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_84_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_85_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_85_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_86_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_86_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_87_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_87_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_88_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_88_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_89_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_89_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8a_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8a_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8b_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8b_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8c_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8c_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8d_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8d_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8e_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8e_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8f_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_8f_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_90_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_90_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_91_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_91_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_92_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_92_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_93_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_93_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_94_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_94_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_95_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_95_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_96_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_96_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_97_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_97_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_98_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_98_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_99_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_99_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9a_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9a_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9b_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9b_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9c_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9c_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9d_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9d_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9e_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9e_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9f_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_9f_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_a9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_aa_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_aa_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ab_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ab_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ac_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ac_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ad_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ad_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ae_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ae_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_af_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_af_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_b9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ba_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ba_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bb_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_bb_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_bc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bd_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_bd_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_be_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_be_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_bf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_c9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ca_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ca_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cb_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_cb_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_cc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cd_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_cd_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ce_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ce_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_cf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_d9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_da_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_da_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_db_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_db_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_dc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dd_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_dd_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_de_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_de_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_df_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_df_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_e9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ea_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ea_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_eb_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_eb_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ec_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ec_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ed_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ed_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ee_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ee_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ef_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ef_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f0_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f0_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f1_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f1_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f2_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f3_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f3_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f4_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f4_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f5_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f5_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f6_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f6_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f7_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f7_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f8_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f8_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f9_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_f9_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fa_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_fa_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fb_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_fb_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_fc_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fd_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_fd_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fe_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_fe_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ff_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klatin1_ff_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_length_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klength_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_lessPrecision_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klessPrecision_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_than_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kless_than_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_let_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_letter_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kletter_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_line_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kline_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_linear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klinear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_list_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klist_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_literal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kliteral_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler1_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kLoadHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler2_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kLoadHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler3_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kLoadHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler4_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kLoadHandler4Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler5_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kLoadHandler5Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_localeMatcher_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::klocaleMatcher_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klocale_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_long_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klong_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_loose_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kloose_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_lower_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::klower_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ltr_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kltr_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::km_string))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell(self) -> Tagged_ReadOnly_FeedbackCell {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<FeedbackCell>(self.object_at(root_index::kManyClosuresCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kManyClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_all_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kmatch_all_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kmatch_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_byte_length_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmax_byte_length_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_safe_integer(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kMaxSafeInteger))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_uint_32(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kMaxUInt32))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximumFractionDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmaximumFractionDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximumSignificantDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmaximumSignificantDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_medium_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kmedium_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_handler_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kMegaDomHandlerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kmega_dom_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_megamorphic_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kmegamorphic_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mergeFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmergeFields_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_object_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kJSMessageObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmessage_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kMetaMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kmeta_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microsecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmicrosecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_microsecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmicrosecondsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmicroseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_millisecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmillisecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_millisecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmillisecondsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmilliseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_min2_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kmin2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimalDays_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminimalDays_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimumFractionDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminimumFractionDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimumIntegerDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminimumIntegerDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimumSignificantDigits_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminimumSignificantDigits_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minusSign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminusSign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_0(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kminus_0))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_Infinity_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminus_Infinity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kMinusInfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kminus_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_zero_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kMinusZeroValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minute_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kminute_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutesDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminutesDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kminutes_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_entry_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSourceTextModuleInfoEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kModuleInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_request_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kModuleRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_monthCode_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmonthCode_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_monthDayFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmonthDayFromFields_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kmonth_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_monthsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmonthsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_monthsInYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmonthsInYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kmonths_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_morePrecision_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmorePrecision_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_multiline_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kmultiline_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kname_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_to_index_hash_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kNameToIndexHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knan_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanosecond_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knanosecond_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanosecondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knanosecondsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knanoseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrowSymbol_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knarrowSymbol_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knarrow_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_context_index_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::knative_context_index_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ScopeInfo>(self.object_at(root_index::kNativeScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knative_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_negative_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knegative_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_never_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knever_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_next_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knext_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nine_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knine_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_no_closures_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kNoClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_none_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nonextensible_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::knonextensible_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_indexed_interceptor_info(self) -> Tagged_ReadOnly_InterceptorInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InterceptorInfo>(
            self.object_at(root_index::kNoOpIndexedInterceptorInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_named_interceptor_info(self) -> Tagged_ReadOnly_InterceptorInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InterceptorInfo>(
            self.object_at(root_index::kNoOpNamedInterceptorInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_normal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knormal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_equal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knot_equal_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_mapped_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::knot_mapped_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_notation_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knotation_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kNullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knull_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knull_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_value(self) -> Tagged_ReadOnly_Null {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Null>(self.object_at(root_index::kNullValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kNumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::knumber_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knumber_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numberingSystem_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knumberingSystem_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numberingSystems_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knumberingSystems_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numeric_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::knumeric_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ko_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kObjectBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kobject_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_template_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kObjectTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kobject_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_offsetNanoseconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::koffsetNanoseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::koffset_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ok_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kok_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_on_heap_basic_block_profiler_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kOnHeapBasicBlockProfilerDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_closure_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kOneClosureCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_pointer_filler_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kOnePointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_brace_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kopen_brace_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_bracket_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kopen_bracket_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_parenthesis_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kopen_parenthesis_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_optimized_out(self) -> Tagged_ReadOnly_OptimizedOut {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<OptimizedOut>(self.object_at(root_index::kOptimizedOut))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_map_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kOrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_set_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kOrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kOrderedNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordinal_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kordinal_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_other_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kother_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_overflow_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::koverflow_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ownKeys_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kownKeys_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kp_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percentSign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kpercentSign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kpercent_sign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kpercent_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_pipe_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kpipe_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plainDate_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kplainDate_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plainTime_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kplainTime_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plusSign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kplusSign_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kplus_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_position_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kposition_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_preallocated_number_string_table(self) -> Tagged_ReadOnly_FixedArray {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<FixedArray>(
            self.object_at(root_index::kPreallocatedNumberStringTable),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_preparse_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_preventExtensions_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kpreventExtensions_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_private_constructor_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kprivate_constructor_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_awaited_by_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kpromise_awaited_by_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_capability_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPromiseCapabilityMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_debug_message_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kpromise_debug_message_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_forwarding_handler_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kpromise_forwarding_handler_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_fulfill_reaction_job_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kPromiseFulfillReactionJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_handled_by_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kpromise_handled_by_symbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_promise_hole_value(self) -> Tagged_ReadOnly_PromiseHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<PromiseHole>(self.object_at(root_index::kPromiseHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reaction_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPromiseReactionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reject_reaction_job_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kPromiseRejectReactionJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_resolve_thenable_job_task_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kPromiseResolveThenableJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kpromise_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPropertyArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_property_cell_hole_value(self) -> Tagged_ReadOnly_PropertyCellHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<PropertyCellHole>(
            self.object_at(root_index::kPropertyCellHoleValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_descriptor_object_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPropertyDescriptorObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kProtectedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_weak_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kProtectedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proto_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kproto_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kPrototypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_shared_closure_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kPrototypeSharedClosureInfoMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kprototype_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kproxy_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kq_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_quarter_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kquarter_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_query_colon_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kquery_colon_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_question_mark_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kquestion_mark_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kr_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_json_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kraw_json_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kraw_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_read_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kread_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_boilerplate_description_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kRegExpBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_wrapper_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kRegExpDataWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_match_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kRegExpMatchInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_input_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kregexp_result_regexp_input_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_last_index_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kregexp_result_regexp_last_index_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kregexp_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_region_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kregion_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_registered_symbol_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kRegisteredSymbolTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reject_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kreject_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_relatedYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::krelatedYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_relativeTo_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::krelativeTo_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_replace_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kreplace_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kresizable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_resolve_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kresolve_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_return_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kreturn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_revoke_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::krevoke_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_roundingIncrement_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kroundingIncrement_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_roundingMode_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kroundingMode_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_roundingPriority_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kroundingPriority_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_rtl_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::krtl_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ks_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_scientific_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kscientific_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_scope_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_context_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kScriptContextTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kScriptMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_or_module_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kScriptOrModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kscript_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sealed_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::ksealed_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_search_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::ksearch_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_second_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_secondsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksecondsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kseconds_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksegment_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_self_reference_marker(self) -> Tagged_ReadOnly_SelfReferenceMarker {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<SelfReferenceMarker>(
            self.object_at(root_index::kSelfReferenceMarker),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_semicolon_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksemicolon_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sensitivity_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksensitivity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sentence_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksentence_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sep_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksep_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_setPrototypeOf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksetPrototypeOf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_space_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kset_space_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kset_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seven_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kseven_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_scope_info(self) -> Tagged_ReadOnly_ScopeInfo {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ScopeInfo>(self.object_at(root_index::kShadowRealmScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kSharedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kSharedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSharedFunctionInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_wrapper_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSharedFunctionInfoWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSharedSeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSharedSeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kshared_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kSharedUncachedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kSharedUncachedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_short_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kshort_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_signDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksignDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSimpleNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_number_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSimpleNumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_single_quote_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksingle_quote_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_six_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksix_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_size_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksize_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_slash_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kslash_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSlicedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSlicedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sloppy_arguments_elements_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSloppyArgumentsElementsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_map_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSmallOrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_set_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSmallOrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kSmallOrderedNameDictionaryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_smallestUnit_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksmallestUnit_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_max_value_plus_one(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kSmiMaxValuePlusOne))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_min_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kSmiMinValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sort_state_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSortStateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sourceText_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksourceText_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksource_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_module_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSourceTextModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_space_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kspace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_species_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kspecies_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_split_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::ksplit_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stackTraceLimit_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstackTraceLimit_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_frame_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStackFrameInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kstack_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStackTraceInfoMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_stale_register(self) -> Tagged_ReadOnly_StaleRegister {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<StaleRegister>(self.object_at(root_index::kStaleRegister))
    }

    #[inline(always)]
    pub unsafe fn unchecked_standard_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstandard_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_startRange_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstartRange_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_static_initializer_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstatic_initializer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sticky_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksticky_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler0_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStoreHandler0Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler1_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStoreHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler2_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStoreHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler3_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kStoreHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strict_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kstrict_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kstring_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstring_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_stripIfInteger_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kstripIfInteger_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_style_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kstyle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksuppressed_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_swiss_name_dictionary_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSwissNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSymbolMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ksymbol_species_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ksymbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_synthetic_module_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kSyntheticModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_target_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktarget_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tdz_hole_value(self) -> Tagged_ReadOnly_TdzHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<TdzHole>(self.object_at(root_index::kTdzHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_function_literal_id_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::ktemplate_literal_function_literal_id_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_slot_id_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::ktemplate_literal_slot_id_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_object_description_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTemplateObjectDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_term_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kterm_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_termination_exception(self) -> Tagged_ReadOnly_TerminationException {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<TerminationException>(
            self.object_at(root_index::kTerminationException),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_textInfo_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktextInfo_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_the_hole_value(self) -> Tagged_ReadOnly_TheHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<TheHole>(self.object_at(root_index::kTheHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_then_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kthen_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kThinOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kThinTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_this_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kthis_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_three_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kthree_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_throw_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kthrow_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tilde_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktilde_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_timeStyle_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimeStyle_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timeZoneId_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimeZoneId_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timeZoneName_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimeZoneName_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timeZone_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimeZone_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timeZones_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimeZones_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timed_out_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktimed_out_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_toJSON_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktoJSON_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_toString_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktoString_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_primitive_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kto_primitive_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_tag_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kto_string_tag_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_total_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktotal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trailingZeroDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktrailingZeroDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_transition_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTransitionArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktrue_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_value(self) -> Tagged_ReadOnly_True {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<True>(self.object_at(root_index::kTrueValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trunc_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktrunc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_byte_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTrustedByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTrustedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_foreign_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTrustedForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_weak_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTrustedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tuple2_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTuple2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_bitset_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurbofanBitsetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_heap_constant_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurbofanHeapConstantTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_other_number_constant_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kTurbofanOtherNumberConstantTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_range_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurbofanRangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_union_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurbofanUnionTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64range_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kTurboshaftFloat64RangeTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64set_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurboshaftFloat64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32range_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurboshaftWord32RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32set_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurboshaftWord32SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64range_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurboshaftWord64RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64set_type_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTurboshaftWord64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_digit_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::ktwo_digit_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_pointer_filler_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kTwoPointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktwo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ktype_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ku_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncachedExternalInternalizedOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncachedExternalInternalizedTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_one_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncachedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_two_byte_string_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncachedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_and_job_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncompiledDataWithPreparseDataAndJobMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncompiledDataWithPreparseDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncompiledDataWithoutPreparseDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_with_job_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kUncompiledDataWithoutPreparseDataWithJobMap),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_undefined_context_cell(self) -> Tagged_ReadOnly_ContextCell {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<ContextCell>(self.object_at(root_index::kUndefinedContextCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kUndefinedMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_nan_value(self) -> Tagged_ReadOnly_HeapNumber {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<HeapNumber>(self.object_at(root_index::kUndefinedNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kundefined_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kundefined_to_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_value(self) -> Tagged_ReadOnly_Undefined {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Undefined>(self.object_at(root_index::kUndefinedValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_underscore_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kunderscore_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicodeSets_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kunicodeSets_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kunicode_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_heap_number_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kUninitializedHeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kuninitialized_symbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_value(self) -> Tagged_ReadOnly_UninitializedHole {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<UninitializedHole>(
            self.object_at(root_index::kUninitializedValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unitDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kunitDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kunit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unknown_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kunknown_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unscopables_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kunscopables_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_upper_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kupper_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_usage_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kusage_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_useGrouping_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kuseGrouping_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kv_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_valueOf_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kvalueOf_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kvalue_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_variants_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kvariants_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kw_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_capi_function_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmCapiFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_continuation_object_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmContinuationObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_cross_instance_call_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kwasm_cross_instance_call_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_cache_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kwasm_debug_proxy_cache_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_names_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kwasm_debug_proxy_names_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_for_imports_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(
            self.object_at(root_index::kWasmDispatchTableForImportsMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmDispatchTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmExceptionTagMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kwasm_exception_tag_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_values_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(
            self.object_at(root_index::kwasm_exception_values_symbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exported_function_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmExportedFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_fast_api_call_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmFastApiCallDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_func_ref_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmFuncRefMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_import_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmImportDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_internal_function_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmInternalFunctionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null(self) -> Tagged_ReadOnly_WasmNull {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<WasmNull>(self.object_at(root_index::kWasmNull))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmNullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_resume_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmResumeDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_stack_object_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmStackObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_string_view_iter_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmStringViewIterMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_suspender_object_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmSuspenderObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_trusted_instance_data_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmTrustedInstanceDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_type_info_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWasmTypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_uncatchable_symbol(self) -> Tagged_ReadOnly_Symbol {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Symbol>(self.object_at(root_index::kwasm_uncatchable_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_array_list_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWeakArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_cell_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWeakCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_homomorphic_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<Map>(self.object_at(root_index::kWeakHomomorphicFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekInfo_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kweekInfo_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekOfYear_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kweekOfYear_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kweek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekday_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kweekday_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekend_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kweekend_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeksDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kweeksDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kweeks_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_with_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kwith_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_word_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kword_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_writable_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kwritable_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_written_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kwritten_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kx_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::ky_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_yearMonthFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kyearMonthFromFields_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_yearName_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kyearName_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_yearOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kyearOfWeek_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kyear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_yearsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(
            self.object_at(root_index::kyearsDisplay_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kyears_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kz_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_zero_string(self) -> Tagged_ReadOnly_InternalizedString {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<InternalizedString>(self.object_at(root_index::kzero_string))
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncompiled_data_with_preparse_data_and_job_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncompiled_data_with_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncompiled_data_without_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uncompiled_data_without_preparse_data_with_job_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn undefined_context_cell(self) -> Tagged_ReadOnly_ContextCell {
        self.unchecked_undefined_context_cell()
    }

    #[inline(always)]
    pub unsafe fn undefined_map(self) -> Tagged_ReadOnly_Map { self.unchecked_undefined_map() }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(self) -> Tagged_ReadOnly_HeapNumber { self.unchecked_undefined_nan_value() }

    #[inline(always)]
    pub unsafe fn undefined_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_undefined_string() }

    #[inline(always)]
    pub unsafe fn undefined_to_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_undefined_to_string()
    }

    #[inline(always)]
    pub unsafe fn undefined_value(self) -> Tagged_ReadOnly_Undefined { self.unchecked_undefined_value() }

    #[inline(always)]
    pub unsafe fn underscore_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_underscore_string() }

    #[inline(always)]
    pub unsafe fn unicodeSets_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_unicodeSets_string() }

    #[inline(always)]
    pub unsafe fn unicode_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_unicode_string() }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_uninitialized_heap_number_map()
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_uninitialized_symbol() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn uninitialized_value(self) -> Tagged_ReadOnly_UninitializedHole {
        self.unchecked_uninitialized_value()
    }

    #[inline(always)]
    pub unsafe fn unitDisplay_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_unitDisplay_string() }

    #[inline(always)]
    pub unsafe fn unit_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_unit_string() }

    #[inline(always)]
    pub unsafe fn unknown_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_unknown_string() }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_unscopables_symbol() }

    #[inline(always)]
    pub unsafe fn upper_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_upper_string() }

    #[inline(always)]
    pub unsafe fn usage_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_usage_string() }

    #[inline(always)]
    pub unsafe fn useGrouping_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_useGrouping_string() }

    #[inline(always)]
    pub unsafe fn v_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_v_string() }

    #[inline(always)]
    pub unsafe fn valueOf_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_valueOf_string() }

    #[inline(always)]
    pub unsafe fn value_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_value_string() }

    #[inline(always)]
    pub unsafe fn variants_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_variants_string() }

    #[inline(always)]
    pub unsafe fn w_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_w_string() }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_capi_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_continuation_object_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_wasm_cross_instance_call_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_wasm_debug_proxy_cache_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_wasm_debug_proxy_names_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_dispatch_table_for_imports_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_dispatch_table_map() }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_exception_tag_map() }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_wasm_exception_tag_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(self) -> Tagged_ReadOnly_Symbol {
        self.unchecked_wasm_exception_values_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_exported_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_fast_api_call_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_func_ref_map() }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_import_data_map() }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_internal_function_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_null(self) -> Tagged_ReadOnly_WasmNull { self.unchecked_wasm_null() }

    #[inline(always)]
    pub unsafe fn wasm_null_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_null_map() }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_resume_data_map() }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_stack_object_map() }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_string_view_iter_map() }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_suspender_object_map() }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_wasm_trusted_instance_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(self) -> Tagged_ReadOnly_Map { self.unchecked_wasm_type_info_map() }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(self) -> Tagged_ReadOnly_Symbol { self.unchecked_wasm_uncatchable_symbol() }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(self) -> Tagged_ReadOnly_Map { self.unchecked_weak_array_list_map() }

    #[inline(always)]
    pub unsafe fn weak_cell_map(self) -> Tagged_ReadOnly_Map { self.unchecked_weak_cell_map() }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(self) -> Tagged_ReadOnly_Map { self.unchecked_weak_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(self) -> Tagged_ReadOnly_Map {
        self.unchecked_weak_homomorphic_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn weekInfo_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_weekInfo_string() }

    #[inline(always)]
    pub unsafe fn weekOfYear_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_weekOfYear_string() }

    #[inline(always)]
    pub unsafe fn week_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_week_string() }

    #[inline(always)]
    pub unsafe fn weekday_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_weekday_string() }

    #[inline(always)]
    pub unsafe fn weekend_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_weekend_string() }

    #[inline(always)]
    pub unsafe fn weeksDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_weeksDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn weeks_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_weeks_string() }

    #[inline(always)]
    pub unsafe fn with_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_with_string() }

    #[inline(always)]
    pub unsafe fn word_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_word_string() }

    #[inline(always)]
    pub unsafe fn writable_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_writable_string() }

    #[inline(always)]
    pub unsafe fn written_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_written_string() }

    #[inline(always)]
    pub unsafe fn x_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_x_string() }

    #[inline(always)]
    pub unsafe fn y_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_y_string() }

    #[inline(always)]
    pub unsafe fn yearMonthFromFields_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_yearMonthFromFields_string()
    }

    #[inline(always)]
    pub unsafe fn yearName_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_yearName_string() }

    #[inline(always)]
    pub unsafe fn yearOfWeek_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_yearOfWeek_string() }

    #[inline(always)]
    pub unsafe fn year_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_year_string() }

    #[inline(always)]
    pub unsafe fn yearsDisplay_string(self) -> Tagged_ReadOnly_InternalizedString {
        self.unchecked_yearsDisplay_string()
    }

    #[inline(always)]
    pub unsafe fn years_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_years_string() }

    #[inline(always)]
    pub unsafe fn z_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_z_string() }

    #[inline(always)]
    pub unsafe fn zero_string(self) -> Tagged_ReadOnly_InternalizedString { self.unchecked_zero_string() }

    #[inline(always)]
    pub unsafe fn boolean_value(self, value: bool) -> Tagged_ReadOnly_Boolean {
        if value {
            Tagged_ReadOnly_Boolean::internal_new_T_824_9c2c7::<True>(self.true_value())
        } else {
            Tagged_ReadOnly_Boolean::internal_new_T_824_9c2c7::<False>(self.false_value())
        }
    }

    #[inline(always)]
    pub unsafe fn single_character_string(self, code: i32) -> Tagged_ReadOnly_String_ {
        internal_UncheckedCast_Tagged_Object_244_d91a7::<String_>(
            self.object_at(RootsTable::SingleCharacterStringIndex(code)),
        )
    }

    #[inline(always)]
    pub unsafe fn first_name_for_protector(self) -> usize { self.address_at(root_index::kFirstNameForProtector) }

    #[inline(always)]
    pub unsafe fn last_name_for_protector(self) -> usize { self.address_at(root_index::kLastNameForProtector) }

    #[inline(always)]
    pub unsafe fn IsNameForProtector(self, object: Tagged_HeapObject) -> bool {
        IsInRange_usize_usize(object.base.ptr(), self.first_name_for_protector(), self.last_name_for_protector())
    }

    #[inline(always)]
    pub unsafe fn object_at(self, root_index: RootIndex) -> Tagged_Object {
        Tagged_Object::new_usize(self.address_at(root_index))
    }

    #[inline(always)]
    pub unsafe fn address_at(self, root_index: RootIndex) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(crate::static_roots::AddressOf(
            root_index,
        ))
    }
}

const _: () = assert!(root_index::kUndefinedValue as i32 == Internals::kUndefinedValueRootIndex);

const _: () = assert!(root_index::kTheHoleValue as i32 == Internals::kTheHoleValueRootIndex);

const _: () = assert!(root_index::kNullValue as i32 == Internals::kNullValueRootIndex);

const _: () = assert!(root_index::kTrueValue as i32 == Internals::kTrueValueRootIndex);

const _: () = assert!(root_index::kFalseValue as i32 == Internals::kFalseValueRootIndex);

const _: () = assert!(root_index::kempty_string as i32 == Internals::kEmptyStringRootIndex);

pub static RootsTable_root_names_: rt::Global<[*const i8; RootsTable::kEntriesCount]> = rt::Global::new([
    c"undefined_value".as_ptr(),
    c"the_hole_value".as_ptr(),
    c"null_value".as_ptr(),
    c"true_value".as_ptr(),
    c"false_value".as_ptr(),
    c"empty_string".as_ptr(),
    c"prototype_string".as_ptr(),
    c"name_string".as_ptr(),
    c"length_string".as_ptr(),
    c"byte_array_map".as_ptr(),
    c"fixed_array_map".as_ptr(),
    c"fixed_cow_array_map".as_ptr(),
    c"fixed_double_array_map".as_ptr(),
    c"hash_table_map".as_ptr(),
    c"symbol_map".as_ptr(),
    c"seq_one_byte_string_map".as_ptr(),
    c"internalized_one_byte_string_map".as_ptr(),
    c"shared_function_info_map".as_ptr(),
    c"cell_map".as_ptr(),
    c"global_property_cell_map".as_ptr(),
    c"heap_number_map".as_ptr(),
    c"transition_array_map".as_ptr(),
    c"property_array_map".as_ptr(),
    c"weak_fixed_array_map".as_ptr(),
    c"empty_enum_cache".as_ptr(),
    c"empty_scope_info".as_ptr(),
    c"empty_property_array".as_ptr(),
    c"empty_fixed_array".as_ptr(),
    c"empty_descriptor_array".as_ptr(),
    c"empty_weak_array_list".as_ptr(),
    c"invalid_prototype_validity_cell".as_ptr(),
    c"many_closures_cell".as_ptr(),
    c"arguments_marker".as_ptr(),
    c"exception".as_ptr(),
    c"hash_table_hole_value".as_ptr(),
    c"optimized_out".as_ptr(),
    c"promise_hole_value".as_ptr(),
    c"property_cell_hole_value".as_ptr(),
    c"stale_register".as_ptr(),
    c"termination_exception".as_ptr(),
    c"tdz_hole_value".as_ptr(),
    c"uninitialized_value".as_ptr(),
    c"meta_map".as_ptr(),
    c"weak_homomorphic_fixed_array_map".as_ptr(),
    c"free_space_map".as_ptr(),
    c"one_pointer_filler_map".as_ptr(),
    c"two_pointer_filler_map".as_ptr(),
    c"accessor_info_map".as_ptr(),
    c"array_list_map".as_ptr(),
    c"bigint_map".as_ptr(),
    c"closure_feedback_cell_array_map".as_ptr(),
    c"context_cell_map".as_ptr(),
    c"coverage_info_map".as_ptr(),
    c"dictionary_template_info_map".as_ptr(),
    c"double_string_cache_map".as_ptr(),
    c"feedback_metadata_map".as_ptr(),
    c"feedback_vector_map".as_ptr(),
    c"foreign_map".as_ptr(),
    c"hash_seed_wrapper_map".as_ptr(),
    c"function_template_info_map".as_ptr(),
    c"global_dictionary_map".as_ptr(),
    c"interceptor_info_map".as_ptr(),
    c"many_closures_cell_map".as_ptr(),
    c"mega_dom_handler_map".as_ptr(),
    c"module_info_map".as_ptr(),
    c"name_dictionary_map".as_ptr(),
    c"name_to_index_hash_table_map".as_ptr(),
    c"no_closures_cell_map".as_ptr(),
    c"number_dictionary_map".as_ptr(),
    c"object_boilerplate_description_map".as_ptr(),
    c"object_template_info_map".as_ptr(),
    c"one_closure_cell_map".as_ptr(),
    c"ordered_hash_map_map".as_ptr(),
    c"ordered_hash_set_map".as_ptr(),
    c"ordered_name_dictionary_map".as_ptr(),
    c"preparse_data_map".as_ptr(),
    c"regexp_match_info_map".as_ptr(),
    c"registered_symbol_table_map".as_ptr(),
    c"scope_info_map".as_ptr(),
    c"script_context_table_map".as_ptr(),
    c"sloppy_arguments_elements_map".as_ptr(),
    c"simple_name_dictionary_map".as_ptr(),
    c"simple_number_dictionary_map".as_ptr(),
    c"small_ordered_hash_map_map".as_ptr(),
    c"small_ordered_hash_set_map".as_ptr(),
    c"small_ordered_name_dictionary_map".as_ptr(),
    c"source_text_module_map".as_ptr(),
    c"swiss_name_dictionary_map".as_ptr(),
    c"synthetic_module_map".as_ptr(),
    c"wasm_func_ref_map".as_ptr(),
    c"wasm_null_map".as_ptr(),
    c"wasm_resume_data_map".as_ptr(),
    c"wasm_continuation_object_map".as_ptr(),
    c"wasm_stack_object_map".as_ptr(),
    c"wasm_type_info_map".as_ptr(),
    c"weak_array_list_map".as_ptr(),
    c"ephemeron_hash_table_map".as_ptr(),
    c"embedder_data_array_map".as_ptr(),
    c"weak_cell_map".as_ptr(),
    c"uninitialized_heap_number_map".as_ptr(),
    c"atom_regexp_data_map".as_ptr(),
    c"code_map".as_ptr(),
    c"debug_info_map".as_ptr(),
    c"instruction_stream_map".as_ptr(),
    c"interpreter_data_map".as_ptr(),
    c"ir_regexp_data_map".as_ptr(),
    c"protected_fixed_array_map".as_ptr(),
    c"protected_weak_fixed_array_map".as_ptr(),
    c"regexp_data_map".as_ptr(),
    c"shared_function_info_wrapper_map".as_ptr(),
    c"trusted_foreign_map".as_ptr(),
    c"trusted_weak_fixed_array_map".as_ptr(),
    c"wasm_capi_function_data_map".as_ptr(),
    c"wasm_dispatch_table_map".as_ptr(),
    c"wasm_dispatch_table_for_imports_map".as_ptr(),
    c"wasm_exported_function_data_map".as_ptr(),
    c"wasm_import_data_map".as_ptr(),
    c"wasm_internal_function_map".as_ptr(),
    c"wasm_suspender_object_map".as_ptr(),
    c"wasm_trusted_instance_data_map".as_ptr(),
    c"bytecode_array_map".as_ptr(),
    c"trusted_byte_array_map".as_ptr(),
    c"trusted_fixed_array_map".as_ptr(),
    c"uncompiled_data_without_preparse_data_map".as_ptr(),
    c"uncompiled_data_with_preparse_data_map".as_ptr(),
    c"uncompiled_data_without_preparse_data_with_job_map".as_ptr(),
    c"uncompiled_data_with_preparse_data_and_job_map".as_ptr(),
    c"seq_two_byte_string_map".as_ptr(),
    c"cons_two_byte_string_map".as_ptr(),
    c"cons_one_byte_string_map".as_ptr(),
    c"thin_two_byte_string_map".as_ptr(),
    c"thin_one_byte_string_map".as_ptr(),
    c"sliced_two_byte_string_map".as_ptr(),
    c"sliced_one_byte_string_map".as_ptr(),
    c"external_two_byte_string_map".as_ptr(),
    c"external_one_byte_string_map".as_ptr(),
    c"internalized_two_byte_string_map".as_ptr(),
    c"external_internalized_two_byte_string_map".as_ptr(),
    c"external_internalized_one_byte_string_map".as_ptr(),
    c"uncached_external_internalized_two_byte_string_map".as_ptr(),
    c"uncached_external_internalized_one_byte_string_map".as_ptr(),
    c"uncached_external_two_byte_string_map".as_ptr(),
    c"uncached_external_one_byte_string_map".as_ptr(),
    c"shared_seq_one_byte_string_map".as_ptr(),
    c"shared_seq_two_byte_string_map".as_ptr(),
    c"shared_external_one_byte_string_map".as_ptr(),
    c"shared_external_two_byte_string_map".as_ptr(),
    c"shared_uncached_external_one_byte_string_map".as_ptr(),
    c"shared_uncached_external_two_byte_string_map".as_ptr(),
    c"undefined_map".as_ptr(),
    c"null_map".as_ptr(),
    c"boolean_map".as_ptr(),
    c"hole_map".as_ptr(),
    c"descriptor_array_map".as_ptr(),
    c"on_heap_basic_block_profiler_data_map".as_ptr(),
    c"turbofan_bitset_type_map".as_ptr(),
    c"turbofan_union_type_map".as_ptr(),
    c"turbofan_range_type_map".as_ptr(),
    c"turbofan_heap_constant_type_map".as_ptr(),
    c"turbofan_other_number_constant_type_map".as_ptr(),
    c"turboshaft_word32range_type_map".as_ptr(),
    c"turboshaft_word32set_type_map".as_ptr(),
    c"turboshaft_word64range_type_map".as_ptr(),
    c"turboshaft_word64set_type_map".as_ptr(),
    c"turboshaft_float64range_type_map".as_ptr(),
    c"turboshaft_float64set_type_map".as_ptr(),
    c"sort_state_map".as_ptr(),
    c"wasm_fast_api_call_data_map".as_ptr(),
    c"wasm_string_view_iter_map".as_ptr(),
    c"empty_byte_array".as_ptr(),
    c"empty_object_boilerplate_description".as_ptr(),
    c"empty_array_boilerplate_description".as_ptr(),
    c"empty_closure_feedback_cell_array".as_ptr(),
    c"empty_slow_element_dictionary".as_ptr(),
    c"empty_ordered_hash_map".as_ptr(),
    c"empty_ordered_hash_set".as_ptr(),
    c"empty_feedback_metadata".as_ptr(),
    c"empty_property_dictionary".as_ptr(),
    c"empty_ordered_property_dictionary".as_ptr(),
    c"empty_swiss_property_dictionary".as_ptr(),
    c"noop_named_interceptor_info".as_ptr(),
    c"noop_indexed_interceptor_info".as_ptr(),
    c"empty_array_list".as_ptr(),
    c"empty_weak_fixed_array".as_ptr(),
    c"nan_value".as_ptr(),
    c"undefined_nan_value".as_ptr(),
    c"hole_nan_value".as_ptr(),
    c"infinity_value".as_ptr(),
    c"minus_zero_value".as_ptr(),
    c"minus_infinity_value".as_ptr(),
    c"max_safe_integer".as_ptr(),
    c"max_uint_32".as_ptr(),
    c"smi_min_value".as_ptr(),
    c"smi_max_value_plus_one".as_ptr(),
    c"self_reference_marker".as_ptr(),
    c"basic_block_counters_marker".as_ptr(),
    c"global_this_binding_scope_info".as_ptr(),
    c"empty_function_scope_info".as_ptr(),
    c"native_scope_info".as_ptr(),
    c"shadow_realm_scope_info".as_ptr(),
    c"empty_symbol_table".as_ptr(),
    c"undefined_context_cell".as_ptr(),
    c"hash_seed".as_ptr(),
    c"preallocated_number_string_table".as_ptr(),
    c"wasm_null".as_ptr(),
    c"enumerable_string".as_ptr(),
    c"configurable_string".as_ptr(),
    c"value_string".as_ptr(),
    c"writable_string".as_ptr(),
    c"adoptText_string".as_ptr(),
    c"approximatelySign_string".as_ptr(),
    c"baseName_string".as_ptr(),
    c"accounting_string".as_ptr(),
    c"breakType_string".as_ptr(),
    c"calendars_string".as_ptr(),
    c"cardinal_string".as_ptr(),
    c"caseFirst_string".as_ptr(),
    c"ceil_string".as_ptr(),
    c"compare_string".as_ptr(),
    c"collation_string".as_ptr(),
    c"collations_string".as_ptr(),
    c"compact_string".as_ptr(),
    c"compactDisplay_string".as_ptr(),
    c"currency_string".as_ptr(),
    c"currencyDisplay_string".as_ptr(),
    c"currencySign_string".as_ptr(),
    c"dateStyle_string".as_ptr(),
    c"dateTimeField_string".as_ptr(),
    c"dayPeriod_string".as_ptr(),
    c"daysDisplay_string".as_ptr(),
    c"decimal_string".as_ptr(),
    c"dialect_string".as_ptr(),
    c"digital_string".as_ptr(),
    c"endRange_string".as_ptr(),
    c"engineering_string".as_ptr(),
    c"exceptZero_string".as_ptr(),
    c"expand_string".as_ptr(),
    c"exponentInteger_string".as_ptr(),
    c"exponentMinusSign_string".as_ptr(),
    c"exponentSeparator_string".as_ptr(),
    c"fallback_string".as_ptr(),
    c"first_string".as_ptr(),
    c"firstDay_string".as_ptr(),
    c"firstDayOfWeek_string".as_ptr(),
    c"floor_string".as_ptr(),
    c"format_string".as_ptr(),
    c"formatMatcher_string".as_ptr(),
    c"fraction_string".as_ptr(),
    c"fractionalDigits_string".as_ptr(),
    c"fractionalSecond_string".as_ptr(),
    c"full_string".as_ptr(),
    c"granularity_string".as_ptr(),
    c"grapheme_string".as_ptr(),
    c"group_string".as_ptr(),
    c"h11_string".as_ptr(),
    c"h12_string".as_ptr(),
    c"h23_string".as_ptr(),
    c"h24_string".as_ptr(),
    c"halfCeil_string".as_ptr(),
    c"halfEven_string".as_ptr(),
    c"halfExpand_string".as_ptr(),
    c"halfFloor_string".as_ptr(),
    c"halfTrunc_string".as_ptr(),
    c"hour12_string".as_ptr(),
    c"hourCycle_string".as_ptr(),
    c"hourCycles_string".as_ptr(),
    c"hoursDisplay_string".as_ptr(),
    c"ideo_string".as_ptr(),
    c"ignorePunctuation_string".as_ptr(),
    c"Invalid_Date_string".as_ptr(),
    c"integer_string".as_ptr(),
    c"isWordLike_string".as_ptr(),
    c"kana_string".as_ptr(),
    c"language_string".as_ptr(),
    c"languageDisplay_string".as_ptr(),
    c"lessPrecision_string".as_ptr(),
    c"letter_string".as_ptr(),
    c"list_string".as_ptr(),
    c"literal_string".as_ptr(),
    c"locale_string".as_ptr(),
    c"localeMatcher_string".as_ptr(),
    c"loose_string".as_ptr(),
    c"lower_string".as_ptr(),
    c"ltr_string".as_ptr(),
    c"maximumFractionDigits_string".as_ptr(),
    c"maximumSignificantDigits_string".as_ptr(),
    c"microsecondsDisplay_string".as_ptr(),
    c"millisecondsDisplay_string".as_ptr(),
    c"min2_string".as_ptr(),
    c"minimalDays_string".as_ptr(),
    c"minimumFractionDigits_string".as_ptr(),
    c"minimumIntegerDigits_string".as_ptr(),
    c"minimumSignificantDigits_string".as_ptr(),
    c"minus_0".as_ptr(),
    c"minusSign_string".as_ptr(),
    c"minutesDisplay_string".as_ptr(),
    c"monthsDisplay_string".as_ptr(),
    c"morePrecision_string".as_ptr(),
    c"nan_string".as_ptr(),
    c"nanosecondsDisplay_string".as_ptr(),
    c"narrowSymbol_string".as_ptr(),
    c"negative_string".as_ptr(),
    c"never_string".as_ptr(),
    c"none_string".as_ptr(),
    c"notation_string".as_ptr(),
    c"normal_string".as_ptr(),
    c"numberingSystem_string".as_ptr(),
    c"numberingSystems_string".as_ptr(),
    c"numeric_string".as_ptr(),
    c"ordinal_string".as_ptr(),
    c"percentSign_string".as_ptr(),
    c"plusSign_string".as_ptr(),
    c"quarter_string".as_ptr(),
    c"region_string".as_ptr(),
    c"relatedYear_string".as_ptr(),
    c"roundingPriority_string".as_ptr(),
    c"rtl_string".as_ptr(),
    c"scientific_string".as_ptr(),
    c"secondsDisplay_string".as_ptr(),
    c"segment_string".as_ptr(),
    c"SegmentIterator_string".as_ptr(),
    c"Segments_string".as_ptr(),
    c"sensitivity_string".as_ptr(),
    c"sep_string".as_ptr(),
    c"shared_string".as_ptr(),
    c"signDisplay_string".as_ptr(),
    c"standard_string".as_ptr(),
    c"startRange_string".as_ptr(),
    c"strict_string".as_ptr(),
    c"stripIfInteger_string".as_ptr(),
    c"style_string".as_ptr(),
    c"term_string".as_ptr(),
    c"textInfo_string".as_ptr(),
    c"timeStyle_string".as_ptr(),
    c"timeZones_string".as_ptr(),
    c"trailingZeroDisplay_string".as_ptr(),
    c"trunc_string".as_ptr(),
    c"two_digit_string".as_ptr(),
    c"type_string".as_ptr(),
    c"unknown_string".as_ptr(),
    c"upper_string".as_ptr(),
    c"usage_string".as_ptr(),
    c"useGrouping_string".as_ptr(),
    c"unitDisplay_string".as_ptr(),
    c"variants_string".as_ptr(),
    c"weekday_string".as_ptr(),
    c"weekend_string".as_ptr(),
    c"weeksDisplay_string".as_ptr(),
    c"weekInfo_string".as_ptr(),
    c"yearName_string".as_ptr(),
    c"yearsDisplay_string".as_ptr(),
    c"ascii_nul_string".as_ptr(),
    c"ascii_soh_string".as_ptr(),
    c"ascii_stx_string".as_ptr(),
    c"ascii_etx_string".as_ptr(),
    c"ascii_eot_string".as_ptr(),
    c"ascii_enq_string".as_ptr(),
    c"ascii_ack_string".as_ptr(),
    c"ascii_bel_string".as_ptr(),
    c"ascii_bs_string".as_ptr(),
    c"ascii_ht_string".as_ptr(),
    c"ascii_lf_string".as_ptr(),
    c"ascii_vt_string".as_ptr(),
    c"ascii_ff_string".as_ptr(),
    c"ascii_cr_string".as_ptr(),
    c"ascii_so_string".as_ptr(),
    c"ascii_si_string".as_ptr(),
    c"ascii_dle_string".as_ptr(),
    c"ascii_dc1_string".as_ptr(),
    c"ascii_dc2_string".as_ptr(),
    c"ascii_dc3_string".as_ptr(),
    c"ascii_dc4_string".as_ptr(),
    c"ascii_nak_string".as_ptr(),
    c"ascii_syn_string".as_ptr(),
    c"ascii_etb_string".as_ptr(),
    c"ascii_can_string".as_ptr(),
    c"ascii_em_string".as_ptr(),
    c"ascii_sub_string".as_ptr(),
    c"ascii_esc_string".as_ptr(),
    c"ascii_fs_string".as_ptr(),
    c"ascii_gs_string".as_ptr(),
    c"ascii_rs_string".as_ptr(),
    c"ascii_us_string".as_ptr(),
    c"space_string".as_ptr(),
    c"exclamation_mark_string".as_ptr(),
    c"double_quotes_string".as_ptr(),
    c"hash_string".as_ptr(),
    c"dollar_string".as_ptr(),
    c"percent_sign_string".as_ptr(),
    c"ampersand_string".as_ptr(),
    c"single_quote_string".as_ptr(),
    c"open_parenthesis_string".as_ptr(),
    c"close_parenthesis_string".as_ptr(),
    c"asterisk_string".as_ptr(),
    c"plus_string".as_ptr(),
    c"comma_string".as_ptr(),
    c"minus_string".as_ptr(),
    c"dot_string".as_ptr(),
    c"slash_string".as_ptr(),
    c"zero_string".as_ptr(),
    c"one_string".as_ptr(),
    c"two_string".as_ptr(),
    c"three_string".as_ptr(),
    c"four_string".as_ptr(),
    c"five_string".as_ptr(),
    c"six_string".as_ptr(),
    c"seven_string".as_ptr(),
    c"eight_string".as_ptr(),
    c"nine_string".as_ptr(),
    c"colon_string".as_ptr(),
    c"semicolon_string".as_ptr(),
    c"less_than_string".as_ptr(),
    c"equals_string".as_ptr(),
    c"greater_than_string".as_ptr(),
    c"question_mark_string".as_ptr(),
    c"at_sign_string".as_ptr(),
    c"A_string".as_ptr(),
    c"B_string".as_ptr(),
    c"C_string".as_ptr(),
    c"D_string".as_ptr(),
    c"E_string".as_ptr(),
    c"F_string".as_ptr(),
    c"G_string".as_ptr(),
    c"H_string".as_ptr(),
    c"I_string".as_ptr(),
    c"J_string".as_ptr(),
    c"K_string".as_ptr(),
    c"L_string".as_ptr(),
    c"M_string".as_ptr(),
    c"N_string".as_ptr(),
    c"O_string".as_ptr(),
    c"P_string".as_ptr(),
    c"Q_string".as_ptr(),
    c"R_string".as_ptr(),
    c"S_string".as_ptr(),
    c"T_string".as_ptr(),
    c"U_string".as_ptr(),
    c"V_string".as_ptr(),
    c"W_string".as_ptr(),
    c"X_string".as_ptr(),
    c"Y_string".as_ptr(),
    c"Z_string".as_ptr(),
    c"open_bracket_string".as_ptr(),
    c"backslash_string".as_ptr(),
    c"close_bracket_string".as_ptr(),
    c"caret_string".as_ptr(),
    c"underscore_string".as_ptr(),
    c"backtick_string".as_ptr(),
    c"a_string".as_ptr(),
    c"b_string".as_ptr(),
    c"c_string".as_ptr(),
    c"d_string".as_ptr(),
    c"e_string".as_ptr(),
    c"f_string".as_ptr(),
    c"g_string".as_ptr(),
    c"h_string".as_ptr(),
    c"i_string".as_ptr(),
    c"j_string".as_ptr(),
    c"k_string".as_ptr(),
    c"l_string".as_ptr(),
    c"m_string".as_ptr(),
    c"n_string".as_ptr(),
    c"o_string".as_ptr(),
    c"p_string".as_ptr(),
    c"q_string".as_ptr(),
    c"r_string".as_ptr(),
    c"s_string".as_ptr(),
    c"t_string".as_ptr(),
    c"u_string".as_ptr(),
    c"v_string".as_ptr(),
    c"w_string".as_ptr(),
    c"x_string".as_ptr(),
    c"y_string".as_ptr(),
    c"z_string".as_ptr(),
    c"open_brace_string".as_ptr(),
    c"pipe_string".as_ptr(),
    c"close_brace_string".as_ptr(),
    c"tilde_string".as_ptr(),
    c"ascii_del_string".as_ptr(),
    c"latin1_80_string".as_ptr(),
    c"latin1_81_string".as_ptr(),
    c"latin1_82_string".as_ptr(),
    c"latin1_83_string".as_ptr(),
    c"latin1_84_string".as_ptr(),
    c"latin1_85_string".as_ptr(),
    c"latin1_86_string".as_ptr(),
    c"latin1_87_string".as_ptr(),
    c"latin1_88_string".as_ptr(),
    c"latin1_89_string".as_ptr(),
    c"latin1_8a_string".as_ptr(),
    c"latin1_8b_string".as_ptr(),
    c"latin1_8c_string".as_ptr(),
    c"latin1_8d_string".as_ptr(),
    c"latin1_8e_string".as_ptr(),
    c"latin1_8f_string".as_ptr(),
    c"latin1_90_string".as_ptr(),
    c"latin1_91_string".as_ptr(),
    c"latin1_92_string".as_ptr(),
    c"latin1_93_string".as_ptr(),
    c"latin1_94_string".as_ptr(),
    c"latin1_95_string".as_ptr(),
    c"latin1_96_string".as_ptr(),
    c"latin1_97_string".as_ptr(),
    c"latin1_98_string".as_ptr(),
    c"latin1_99_string".as_ptr(),
    c"latin1_9a_string".as_ptr(),
    c"latin1_9b_string".as_ptr(),
    c"latin1_9c_string".as_ptr(),
    c"latin1_9d_string".as_ptr(),
    c"latin1_9e_string".as_ptr(),
    c"latin1_9f_string".as_ptr(),
    c"latin1_a0_string".as_ptr(),
    c"latin1_a1_string".as_ptr(),
    c"latin1_a2_string".as_ptr(),
    c"latin1_a3_string".as_ptr(),
    c"latin1_a4_string".as_ptr(),
    c"latin1_a5_string".as_ptr(),
    c"latin1_a6_string".as_ptr(),
    c"latin1_a7_string".as_ptr(),
    c"latin1_a8_string".as_ptr(),
    c"latin1_a9_string".as_ptr(),
    c"latin1_aa_string".as_ptr(),
    c"latin1_ab_string".as_ptr(),
    c"latin1_ac_string".as_ptr(),
    c"latin1_ad_string".as_ptr(),
    c"latin1_ae_string".as_ptr(),
    c"latin1_af_string".as_ptr(),
    c"latin1_b0_string".as_ptr(),
    c"latin1_b1_string".as_ptr(),
    c"latin1_b2_string".as_ptr(),
    c"latin1_b3_string".as_ptr(),
    c"latin1_b4_string".as_ptr(),
    c"latin1_b5_string".as_ptr(),
    c"latin1_b6_string".as_ptr(),
    c"latin1_b7_string".as_ptr(),
    c"latin1_b8_string".as_ptr(),
    c"latin1_b9_string".as_ptr(),
    c"latin1_ba_string".as_ptr(),
    c"latin1_bb_string".as_ptr(),
    c"latin1_bc_string".as_ptr(),
    c"latin1_bd_string".as_ptr(),
    c"latin1_be_string".as_ptr(),
    c"latin1_bf_string".as_ptr(),
    c"latin1_c0_string".as_ptr(),
    c"latin1_c1_string".as_ptr(),
    c"latin1_c2_string".as_ptr(),
    c"latin1_c3_string".as_ptr(),
    c"latin1_c4_string".as_ptr(),
    c"latin1_c5_string".as_ptr(),
    c"latin1_c6_string".as_ptr(),
    c"latin1_c7_string".as_ptr(),
    c"latin1_c8_string".as_ptr(),
    c"latin1_c9_string".as_ptr(),
    c"latin1_ca_string".as_ptr(),
    c"latin1_cb_string".as_ptr(),
    c"latin1_cc_string".as_ptr(),
    c"latin1_cd_string".as_ptr(),
    c"latin1_ce_string".as_ptr(),
    c"latin1_cf_string".as_ptr(),
    c"latin1_d0_string".as_ptr(),
    c"latin1_d1_string".as_ptr(),
    c"latin1_d2_string".as_ptr(),
    c"latin1_d3_string".as_ptr(),
    c"latin1_d4_string".as_ptr(),
    c"latin1_d5_string".as_ptr(),
    c"latin1_d6_string".as_ptr(),
    c"latin1_d7_string".as_ptr(),
    c"latin1_d8_string".as_ptr(),
    c"latin1_d9_string".as_ptr(),
    c"latin1_da_string".as_ptr(),
    c"latin1_db_string".as_ptr(),
    c"latin1_dc_string".as_ptr(),
    c"latin1_dd_string".as_ptr(),
    c"latin1_de_string".as_ptr(),
    c"latin1_df_string".as_ptr(),
    c"latin1_e0_string".as_ptr(),
    c"latin1_e1_string".as_ptr(),
    c"latin1_e2_string".as_ptr(),
    c"latin1_e3_string".as_ptr(),
    c"latin1_e4_string".as_ptr(),
    c"latin1_e5_string".as_ptr(),
    c"latin1_e6_string".as_ptr(),
    c"latin1_e7_string".as_ptr(),
    c"latin1_e8_string".as_ptr(),
    c"latin1_e9_string".as_ptr(),
    c"latin1_ea_string".as_ptr(),
    c"latin1_eb_string".as_ptr(),
    c"latin1_ec_string".as_ptr(),
    c"latin1_ed_string".as_ptr(),
    c"latin1_ee_string".as_ptr(),
    c"latin1_ef_string".as_ptr(),
    c"latin1_f0_string".as_ptr(),
    c"latin1_f1_string".as_ptr(),
    c"latin1_f2_string".as_ptr(),
    c"latin1_f3_string".as_ptr(),
    c"latin1_f4_string".as_ptr(),
    c"latin1_f5_string".as_ptr(),
    c"latin1_f6_string".as_ptr(),
    c"latin1_f7_string".as_ptr(),
    c"latin1_f8_string".as_ptr(),
    c"latin1_f9_string".as_ptr(),
    c"latin1_fa_string".as_ptr(),
    c"latin1_fb_string".as_ptr(),
    c"latin1_fc_string".as_ptr(),
    c"latin1_fd_string".as_ptr(),
    c"latin1_fe_string".as_ptr(),
    c"latin1_ff_string".as_ptr(),
    c"add_string".as_ptr(),
    c"AggregateError_string".as_ptr(),
    c"alphabet_string".as_ptr(),
    c"always_string".as_ptr(),
    c"anonymous_string".as_ptr(),
    c"apply_string".as_ptr(),
    c"Arguments_string".as_ptr(),
    c"arguments_string".as_ptr(),
    c"arguments_to_string".as_ptr(),
    c"Array_string".as_ptr(),
    c"array_to_string".as_ptr(),
    c"ArrayBuffer_string".as_ptr(),
    c"ArrayIterator_string".as_ptr(),
    c"as_string".as_ptr(),
    c"assert_string".as_ptr(),
    c"async_string".as_ptr(),
    c"auto_string".as_ptr(),
    c"BigInt64Array_string".as_ptr(),
    c"BigInt_string".as_ptr(),
    c"bigint_string".as_ptr(),
    c"BigUint64Array_string".as_ptr(),
    c"bind_string".as_ptr(),
    c"blank_string".as_ptr(),
    c"Boolean_string".as_ptr(),
    c"boolean_string".as_ptr(),
    c"boolean_to_string".as_ptr(),
    c"bound__string".as_ptr(),
    c"buffer_string".as_ptr(),
    c"byte_length_string".as_ptr(),
    c"byte_offset_string".as_ptr(),
    c"calendar_string".as_ptr(),
    c"calendarId_string".as_ptr(),
    c"calendarName_string".as_ptr(),
    c"callee_string".as_ptr(),
    c"caller_string".as_ptr(),
    c"cause_string".as_ptr(),
    c"character_string".as_ptr(),
    c"code_string".as_ptr(),
    c"column_string".as_ptr(),
    c"CompileError_string".as_ptr(),
    c"computed_string".as_ptr(),
    c"conjunction_string".as_ptr(),
    c"console_string".as_ptr(),
    c"constrain_string".as_ptr(),
    c"construct_string".as_ptr(),
    c"current_string".as_ptr(),
    c"Date_string".as_ptr(),
    c"date_to_string".as_ptr(),
    c"dateAdd_string".as_ptr(),
    c"dateFromFields_string".as_ptr(),
    c"dateUntil_string".as_ptr(),
    c"day_string".as_ptr(),
    c"dayOfWeek_string".as_ptr(),
    c"dayOfYear_string".as_ptr(),
    c"days_string".as_ptr(),
    c"daysInMonth_string".as_ptr(),
    c"daysInWeek_string".as_ptr(),
    c"daysInYear_string".as_ptr(),
    c"default_string".as_ptr(),
    c"defer_string".as_ptr(),
    c"Deferred_Module_string".as_ptr(),
    c"defineProperty_string".as_ptr(),
    c"deleteProperty_string".as_ptr(),
    c"detached_string".as_ptr(),
    c"direction_string".as_ptr(),
    c"disambiguation_string".as_ptr(),
    c"disjunction_string".as_ptr(),
    c"disposed_string".as_ptr(),
    c"done_string".as_ptr(),
    c"dot_brand_string".as_ptr(),
    c"dot_catch_string".as_ptr(),
    c"dot_default_string".as_ptr(),
    c"dot_for_string".as_ptr(),
    c"dot_generator_object_string".as_ptr(),
    c"dot_home_object_string".as_ptr(),
    c"dot_new_target_string".as_ptr(),
    c"dot_repl_result_string".as_ptr(),
    c"dot_result_string".as_ptr(),
    c"dot_static_home_object_string".as_ptr(),
    c"dot_switch_tag_string".as_ptr(),
    c"dot_this_function_string".as_ptr(),
    c"dotAll_string".as_ptr(),
    c"element_string".as_ptr(),
    c"epochMilliseconds_string".as_ptr(),
    c"epochNanoseconds_string".as_ptr(),
    c"era_string".as_ptr(),
    c"eraYear_string".as_ptr(),
    c"Error_string".as_ptr(),
    c"error_string".as_ptr(),
    c"error_to_string".as_ptr(),
    c"errors_string".as_ptr(),
    c"eval_string".as_ptr(),
    c"EvalError_string".as_ptr(),
    c"exception_string".as_ptr(),
    c"exec_string".as_ptr(),
    c"false_string".as_ptr(),
    c"fields_string".as_ptr(),
    c"FinalizationRegistry_string".as_ptr(),
    c"flags_string".as_ptr(),
    c"Float16Array_string".as_ptr(),
    c"Float32Array_string".as_ptr(),
    c"Float64Array_string".as_ptr(),
    c"fractionalSecondDigits_string".as_ptr(),
    c"from_string".as_ptr(),
    c"function_native_code_string".as_ptr(),
    c"Function_prototype_apply_string".as_ptr(),
    c"Function_prototype_call_string".as_ptr(),
    c"Function_string".as_ptr(),
    c"function_string".as_ptr(),
    c"function_to_string".as_ptr(),
    c"Generator_string".as_ptr(),
    c"get_space_string".as_ptr(),
    c"get_string".as_ptr(),
    c"getOffsetNanosecondsFor_string".as_ptr(),
    c"getOwnPropertyDescriptor_string".as_ptr(),
    c"getPossibleInstantsFor_string".as_ptr(),
    c"getPrototypeOf_string".as_ptr(),
    c"getTimeZoneTransition_string".as_ptr(),
    c"global_string".as_ptr(),
    c"globalThis_string".as_ptr(),
    c"groups_string".as_ptr(),
    c"growable_string".as_ptr(),
    c"has_string".as_ptr(),
    c"hasIndices_string".as_ptr(),
    c"hour_string".as_ptr(),
    c"hours_string".as_ptr(),
    c"hoursInDay_string".as_ptr(),
    c"id_string".as_ptr(),
    c"ignoreCase_string".as_ptr(),
    c"illegal_access_string".as_ptr(),
    c"illegal_argument_string".as_ptr(),
    c"immutable_string".as_ptr(),
    c"index_string".as_ptr(),
    c"indices_string".as_ptr(),
    c"Infinity_string".as_ptr(),
    c"infinity_string".as_ptr(),
    c"inLeapYear_string".as_ptr(),
    c"input_string".as_ptr(),
    c"instance_members_initializer_string".as_ptr(),
    c"Int16Array_string".as_ptr(),
    c"Int32Array_string".as_ptr(),
    c"Int8Array_string".as_ptr(),
    c"isExtensible_string".as_ptr(),
    c"iso8601_string".as_ptr(),
    c"isoDay_string".as_ptr(),
    c"isoHour_string".as_ptr(),
    c"isoMicrosecond_string".as_ptr(),
    c"isoMillisecond_string".as_ptr(),
    c"isoMinute_string".as_ptr(),
    c"isoMonth_string".as_ptr(),
    c"isoNanosecond_string".as_ptr(),
    c"isoSecond_string".as_ptr(),
    c"isoYear_string".as_ptr(),
    c"Iterator_string".as_ptr(),
    c"jsMemoryEstimate_string".as_ptr(),
    c"jsMemoryRange_string".as_ptr(),
    c"keys_string".as_ptr(),
    c"largestUnit_string".as_ptr(),
    c"last_chunk_handling_string".as_ptr(),
    c"lastIndex_string".as_ptr(),
    c"let_string".as_ptr(),
    c"line_string".as_ptr(),
    c"linear_string".as_ptr(),
    c"LinkError_string".as_ptr(),
    c"long_string".as_ptr(),
    c"Map_string".as_ptr(),
    c"MapIterator_string".as_ptr(),
    c"max_byte_length_string".as_ptr(),
    c"medium_string".as_ptr(),
    c"mergeFields_string".as_ptr(),
    c"message_string".as_ptr(),
    c"meta_string".as_ptr(),
    c"microsecond_string".as_ptr(),
    c"microseconds_string".as_ptr(),
    c"millisecond_string".as_ptr(),
    c"milliseconds_string".as_ptr(),
    c"minus_Infinity_string".as_ptr(),
    c"minute_string".as_ptr(),
    c"minutes_string".as_ptr(),
    c"Module_string".as_ptr(),
    c"month_string".as_ptr(),
    c"monthCode_string".as_ptr(),
    c"monthDayFromFields_string".as_ptr(),
    c"months_string".as_ptr(),
    c"monthsInYear_string".as_ptr(),
    c"multiline_string".as_ptr(),
    c"NaN_string".as_ptr(),
    c"nanosecond_string".as_ptr(),
    c"nanoseconds_string".as_ptr(),
    c"narrow_string".as_ptr(),
    c"native_string".as_ptr(),
    c"NFC_string".as_ptr(),
    c"NFD_string".as_ptr(),
    c"NFKC_string".as_ptr(),
    c"NFKD_string".as_ptr(),
    c"not_equal_string".as_ptr(),
    c"null_string".as_ptr(),
    c"null_to_string".as_ptr(),
    c"Number_string".as_ptr(),
    c"number_string".as_ptr(),
    c"number_to_string".as_ptr(),
    c"Object_prototype_string".as_ptr(),
    c"Object_string".as_ptr(),
    c"object_string".as_ptr(),
    c"object_to_string".as_ptr(),
    c"offset_string".as_ptr(),
    c"offsetNanoseconds_string".as_ptr(),
    c"ok_string".as_ptr(),
    c"other_string".as_ptr(),
    c"overflow_string".as_ptr(),
    c"ownKeys_string".as_ptr(),
    c"percent_string".as_ptr(),
    c"plainDate_string".as_ptr(),
    c"plainTime_string".as_ptr(),
    c"position_string".as_ptr(),
    c"preventExtensions_string".as_ptr(),
    c"private_constructor_string".as_ptr(),
    c"Promise_string".as_ptr(),
    c"promise_string".as_ptr(),
    c"proto_string".as_ptr(),
    c"proxy_string".as_ptr(),
    c"Proxy_string".as_ptr(),
    c"query_colon_string".as_ptr(),
    c"RangeError_string".as_ptr(),
    c"raw_json_string".as_ptr(),
    c"raw_string".as_ptr(),
    c"read_string".as_ptr(),
    c"ReferenceError_string".as_ptr(),
    c"ReflectGet_string".as_ptr(),
    c"ReflectHas_string".as_ptr(),
    c"RegExp_string".as_ptr(),
    c"regexp_to_string".as_ptr(),
    c"reject_string".as_ptr(),
    c"relativeTo_string".as_ptr(),
    c"resizable_string".as_ptr(),
    c"ResizableArrayBuffer_string".as_ptr(),
    c"return_string".as_ptr(),
    c"revoke_string".as_ptr(),
    c"roundingIncrement_string".as_ptr(),
    c"roundingMode_string".as_ptr(),
    c"RuntimeError_string".as_ptr(),
    c"Script_string".as_ptr(),
    c"script_string".as_ptr(),
    c"second_string".as_ptr(),
    c"seconds_string".as_ptr(),
    c"sentence_string".as_ptr(),
    c"set_space_string".as_ptr(),
    c"Set_string".as_ptr(),
    c"set_string".as_ptr(),
    c"SetIterator_string".as_ptr(),
    c"setPrototypeOf_string".as_ptr(),
    c"ShadowRealm_string".as_ptr(),
    c"SharedArrayBuffer_string".as_ptr(),
    c"short_string".as_ptr(),
    c"sign_string".as_ptr(),
    c"size_string".as_ptr(),
    c"smallestUnit_string".as_ptr(),
    c"source_string".as_ptr(),
    c"sourceText_string".as_ptr(),
    c"stack_string".as_ptr(),
    c"stackTraceLimit_string".as_ptr(),
    c"static_initializer_string".as_ptr(),
    c"sticky_string".as_ptr(),
    c"String_string".as_ptr(),
    c"string_string".as_ptr(),
    c"string_to_string".as_ptr(),
    c"suppressed_string".as_ptr(),
    c"SuppressedError_string".as_ptr(),
    c"SuspendError_string".as_ptr(),
    c"Symbol_iterator_string".as_ptr(),
    c"Symbol_match_all_string".as_ptr(),
    c"Symbol_replace_string".as_ptr(),
    c"symbol_species_string".as_ptr(),
    c"Symbol_species_string".as_ptr(),
    c"Symbol_split_string".as_ptr(),
    c"Symbol_string".as_ptr(),
    c"symbol_string".as_ptr(),
    c"SyntaxError_string".as_ptr(),
    c"target_string".as_ptr(),
    c"this_string".as_ptr(),
    c"throw_string".as_ptr(),
    c"timed_out_string".as_ptr(),
    c"timeZone_string".as_ptr(),
    c"timeZoneId_string".as_ptr(),
    c"timeZoneName_string".as_ptr(),
    c"toJSON_string".as_ptr(),
    c"toString_string".as_ptr(),
    c"total_string".as_ptr(),
    c"true_string".as_ptr(),
    c"TypedArrayLength_string".as_ptr(),
    c"TypeError_string".as_ptr(),
    c"Uint16Array_string".as_ptr(),
    c"Uint32Array_string".as_ptr(),
    c"Uint8Array_string".as_ptr(),
    c"Uint8ClampedArray_string".as_ptr(),
    c"undefined_string".as_ptr(),
    c"undefined_to_string".as_ptr(),
    c"unicode_string".as_ptr(),
    c"unicodeSets_string".as_ptr(),
    c"unit_string".as_ptr(),
    c"URIError_string".as_ptr(),
    c"UTC_string".as_ptr(),
    c"WeakMap_string".as_ptr(),
    c"WeakRef_string".as_ptr(),
    c"WeakSet_string".as_ptr(),
    c"WebAssemblyException_string".as_ptr(),
    c"WebAssemblyModule_string".as_ptr(),
    c"week_string".as_ptr(),
    c"weekOfYear_string".as_ptr(),
    c"weeks_string".as_ptr(),
    c"with_string".as_ptr(),
    c"word_string".as_ptr(),
    c"written_string".as_ptr(),
    c"year_string".as_ptr(),
    c"yearMonthFromFields_string".as_ptr(),
    c"yearOfWeek_string".as_ptr(),
    c"years_string".as_ptr(),
    c"not_mapped_symbol".as_ptr(),
    c"uninitialized_symbol".as_ptr(),
    c"megamorphic_symbol".as_ptr(),
    c"elements_transition_symbol".as_ptr(),
    c"mega_dom_symbol".as_ptr(),
    c"array_buffer_wasm_memory_symbol".as_ptr(),
    c"call_site_info_symbol".as_ptr(),
    c"class_fields_symbol".as_ptr(),
    c"class_positions_symbol".as_ptr(),
    c"detached_symbol".as_ptr(),
    c"error_end_pos_symbol".as_ptr(),
    c"error_message_symbol".as_ptr(),
    c"error_script_symbol".as_ptr(),
    c"error_stack_symbol".as_ptr(),
    c"error_start_pos_symbol".as_ptr(),
    c"frozen_symbol".as_ptr(),
    c"interpreter_trampoline_symbol".as_ptr(),
    c"native_context_index_symbol".as_ptr(),
    c"nonextensible_symbol".as_ptr(),
    c"promise_debug_message_symbol".as_ptr(),
    c"promise_forwarding_handler_symbol".as_ptr(),
    c"promise_handled_by_symbol".as_ptr(),
    c"promise_awaited_by_symbol".as_ptr(),
    c"regexp_result_regexp_input_symbol".as_ptr(),
    c"regexp_result_regexp_last_index_symbol".as_ptr(),
    c"sealed_symbol".as_ptr(),
    c"template_literal_function_literal_id_symbol".as_ptr(),
    c"template_literal_slot_id_symbol".as_ptr(),
    c"wasm_cross_instance_call_symbol".as_ptr(),
    c"wasm_exception_tag_symbol".as_ptr(),
    c"wasm_exception_values_symbol".as_ptr(),
    c"wasm_uncatchable_symbol".as_ptr(),
    c"wasm_debug_proxy_cache_symbol".as_ptr(),
    c"wasm_debug_proxy_names_symbol".as_ptr(),
    c"async_iterator_symbol".as_ptr(),
    c"intl_fallback_symbol".as_ptr(),
    c"match_symbol".as_ptr(),
    c"search_symbol".as_ptr(),
    c"unscopables_symbol".as_ptr(),
    c"dispose_symbol".as_ptr(),
    c"async_dispose_symbol".as_ptr(),
    c"has_instance_symbol".as_ptr(),
    c"to_string_tag_symbol".as_ptr(),
    c"promise_fulfill_reaction_job_task_map".as_ptr(),
    c"promise_reject_reaction_job_task_map".as_ptr(),
    c"async_resume_task_map".as_ptr(),
    c"callable_task_map".as_ptr(),
    c"callback_task_map".as_ptr(),
    c"promise_resolve_thenable_job_task_map".as_ptr(),
    c"access_check_info_map".as_ptr(),
    c"accessor_pair_map".as_ptr(),
    c"aliased_arguments_entry_map".as_ptr(),
    c"array_boilerplate_description_map".as_ptr(),
    c"async_generator_request_map".as_ptr(),
    c"break_point_map".as_ptr(),
    c"break_point_info_map".as_ptr(),
    c"bytecode_wrapper_map".as_ptr(),
    c"call_site_info_map".as_ptr(),
    c"class_boilerplate_map".as_ptr(),
    c"class_positions_map".as_ptr(),
    c"code_wrapper_map".as_ptr(),
    c"debug_script_scope_info_map".as_ptr(),
    c"enum_cache_map".as_ptr(),
    c"error_stack_data_map".as_ptr(),
    c"for_in_enumerator_holder_map".as_ptr(),
    c"function_template_rare_data_map".as_ptr(),
    c"module_request_map".as_ptr(),
    c"promise_capability_map".as_ptr(),
    c"promise_reaction_map".as_ptr(),
    c"property_descriptor_object_map".as_ptr(),
    c"prototype_info_map".as_ptr(),
    c"prototype_shared_closure_info_map".as_ptr(),
    c"regexp_boilerplate_description_map".as_ptr(),
    c"regexp_data_wrapper_map".as_ptr(),
    c"script_map".as_ptr(),
    c"script_or_module_map".as_ptr(),
    c"module_info_entry_map".as_ptr(),
    c"stack_frame_info_map".as_ptr(),
    c"stack_trace_info_map".as_ptr(),
    c"template_object_description_map".as_ptr(),
    c"tuple2_map".as_ptr(),
    c"wasm_exception_tag_map".as_ptr(),
    c"allocation_site_map".as_ptr(),
    c"constructor_string".as_ptr(),
    c"next_string".as_ptr(),
    c"resolve_string".as_ptr(),
    c"then_string".as_ptr(),
    c"valueOf_string".as_ptr(),
    c"iterator_symbol".as_ptr(),
    c"match_all_symbol".as_ptr(),
    c"replace_symbol".as_ptr(),
    c"species_symbol".as_ptr(),
    c"split_symbol".as_ptr(),
    c"to_primitive_symbol".as_ptr(),
    c"is_concat_spreadable_symbol".as_ptr(),
    c"load_handler1_map".as_ptr(),
    c"load_handler2_map".as_ptr(),
    c"load_handler3_map".as_ptr(),
    c"load_handler4_map".as_ptr(),
    c"load_handler5_map".as_ptr(),
    c"store_handler0_map".as_ptr(),
    c"store_handler1_map".as_ptr(),
    c"store_handler2_map".as_ptr(),
    c"store_handler3_map".as_ptr(),
    c"external_map".as_ptr(),
    c"message_object_map".as_ptr(),
    c"cpp_heap_external_map".as_ptr(),
    c"cpp_gc_managed_base_map".as_ptr(),
    c"arguments_iterator_accessor".as_ptr(),
    c"array_length_accessor".as_ptr(),
    c"bound_function_length_accessor".as_ptr(),
    c"bound_function_name_accessor".as_ptr(),
    c"function_name_accessor".as_ptr(),
    c"function_length_accessor".as_ptr(),
    c"function_prototype_accessor".as_ptr(),
    c"module_namespace_property_accessor".as_ptr(),
    c"string_length_accessor".as_ptr(),
    c"value_unavailable_accessor".as_ptr(),
    c"wrapped_function_length_accessor".as_ptr(),
    c"wrapped_function_name_accessor".as_ptr(),
    c"lazy_closure_accessor".as_ptr(),
    c"empty_script".as_ptr(),
    c"no_elements_protector".as_ptr(),
    c"mega_dom_protector".as_ptr(),
    c"no_profiling_protector".as_ptr(),
    c"no_undetectable_objects_protector".as_ptr(),
    c"is_concat_spreadable_protector".as_ptr(),
    c"array_species_protector".as_ptr(),
    c"typed_array_species_protector".as_ptr(),
    c"no_date_time_configuration_change_protector".as_ptr(),
    c"promise_species_protector".as_ptr(),
    c"regexp_species_protector".as_ptr(),
    c"string_length_protector".as_ptr(),
    c"array_iterator_protector".as_ptr(),
    c"array_buffer_detaching_protector".as_ptr(),
    c"array_buffer_mutable_protector".as_ptr(),
    c"promise_hook_protector".as_ptr(),
    c"promise_resolve_protector".as_ptr(),
    c"map_iterator_protector".as_ptr(),
    c"promise_then_protector".as_ptr(),
    c"set_iterator_protector".as_ptr(),
    c"string_iterator_protector".as_ptr(),
    c"string_wrapper_to_primitive_protector".as_ptr(),
    c"number_string_not_regexp_like_protector".as_ptr(),
    c"string_split_cache".as_ptr(),
    c"regexp_multiple_cache".as_ptr(),
    c"regexp_match_global_atom_cache".as_ptr(),
    c"builtins_constants_table".as_ptr(),
    c"source_text_module_execute_async_module_fulfilled_sfi".as_ptr(),
    c"source_text_module_execute_async_module_rejected_sfi".as_ptr(),
    c"async_disposable_stack_on_fulfilled_shared_fun".as_ptr(),
    c"async_disposable_stack_on_rejected_shared_fun".as_ptr(),
    c"async_dispose_from_sync_dispose_shared_fun".as_ptr(),
    c"proxy_revoke_shared_fun".as_ptr(),
    c"async_from_sync_iterator_close_sync_and_rethrow_shared_fun".as_ptr(),
    c"async_function_await_reject_closure_shared_fun".as_ptr(),
    c"async_function_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_await_reject_closure_shared_fun".as_ptr(),
    c"async_generator_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_yield_with_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_return_closed_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_return_closed_reject_closure_shared_fun".as_ptr(),
    c"async_generator_return_resolve_closure_shared_fun".as_ptr(),
    c"async_iterator_value_unwrap_shared_fun".as_ptr(),
    c"array_from_async_array_like_on_fulfilled_shared_fun".as_ptr(),
    c"array_from_async_array_like_on_rejected_shared_fun".as_ptr(),
    c"array_from_async_iterable_on_fulfilled_shared_fun".as_ptr(),
    c"array_from_async_iterable_on_rejected_shared_fun".as_ptr(),
    c"promise_capability_default_resolve_shared_fun".as_ptr(),
    c"promise_capability_default_reject_shared_fun".as_ptr(),
    c"promise_get_capabilities_executor_shared_fun".as_ptr(),
    c"promise_all_settled_resolve_element_closure_shared_fun".as_ptr(),
    c"promise_all_settled_reject_element_closure_shared_fun".as_ptr(),
    c"promise_all_resolve_element_closure_shared_fun".as_ptr(),
    c"promise_any_reject_element_closure_shared_fun".as_ptr(),
    c"promise_thrower_finally_shared_fun".as_ptr(),
    c"promise_value_thunk_finally_shared_fun".as_ptr(),
    c"promise_then_finally_shared_fun".as_ptr(),
    c"promise_catch_finally_shared_fun".as_ptr(),
    c"shadow_realm_import_value_fulfilled_shared_fun".as_ptr(),
    c"async_iterator_prototype_async_dispose_resolve_closure_shared_fun".as_ptr(),
    c"empty_trusted_byte_array".as_ptr(),
    c"empty_trusted_fixed_array".as_ptr(),
    c"empty_trusted_weak_fixed_array".as_ptr(),
    c"empty_protected_fixed_array".as_ptr(),
    c"empty_protected_weak_fixed_array".as_ptr(),
    c"empty_wasm_dispatch_table".as_ptr(),
    c"smi_string_cache".as_ptr(),
    c"double_string_cache".as_ptr(),
    c"regexp_split_cache".as_ptr(),
    c"cached_bigint_divisor".as_ptr(),
    c"next_cached_bigint_divisor".as_ptr(),
    c"public_symbol_table".as_ptr(),
    c"api_symbol_table".as_ptr(),
    c"api_private_symbol_table".as_ptr(),
    c"script_list".as_ptr(),
    c"materialized_objects".as_ptr(),
    c"detached_contexts".as_ptr(),
    c"feedback_vectors_for_profiling_tools".as_ptr(),
    c"serialized_objects".as_ptr(),
    c"serialized_global_proxy_sizes".as_ptr(),
    c"message_listeners".as_ptr(),
    c"current_microtask".as_ptr(),
    c"weak_refs_keep_during_job".as_ptr(),
    c"functions_marked_for_manual_optimization".as_ptr(),
    c"functions_marked_for_disabled_eager_inlining".as_ptr(),
    c"basic_block_profiling_data".as_ptr(),
    c"shared_wasm_memories".as_ptr(),
    c"locals_block_list_cache".as_ptr(),
    c"js_to_wasm_wrappers".as_ptr(),
    c"wasm_canonical_rtts".as_ptr(),
    c"wasm_shared_canonical_rtts".as_ptr(),
    c"error_stack_getter_fun_template".as_ptr(),
    c"error_stack_setter_fun_template".as_ptr(),
    c"last_script_id".as_ptr(),
    c"last_debugging_id".as_ptr(),
    c"last_stack_trace_id".as_ptr(),
    c"next_template_serial_number".as_ptr(),
    c"construct_stub_create_deopt_pc_offset".as_ptr(),
    c"construct_stub_invoke_deopt_pc_offset".as_ptr(),
    c"deopt_pc_offset_after_adapt_shadow_stack".as_ptr(),
    c"interpreter_entry_return_pc_offset".as_ptr(),
]);

impl RootsTable {
    /// Returns heap number with identical value if it already exists or the empty
    /// handle otherwise.
    pub unsafe fn FindHeapNumber(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value);
        let mut pos = root_index::kFirstHeapNumberRoot;
        while pos <= root_index::kLastHeapNumberRoot {
            let root = internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                Tagged_Object::new_usize(*Self::op_index(this, pos)),
                SourceLocation::CurrentIfDebug(),
            );
            if base_bit_cast_T_144_2b5b3::<f64, usize>(&HeapNumber::value(root.op_arrow())) == bits {
                return Handle::<HeapNumber>::new_usize_ptr(Self::op_index(this, pos));
            }
            op_inc(&raw mut pos);
        }
        Handle::<HeapNumber>::new()
    }
}

impl ReadOnlyRoots {
    /// For `v8_enable_map_packing=true`, this will return a packed (also untagged)
    /// map-word instead of a tagged heap pointer.
    pub unsafe fn one_pointer_filler_map_word(this: *mut Self) -> MapWord {
        MapWord::FromMap(<internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
            (*this).one_pointer_filler_map(),
        ))
    }

    /// Iterate over all the read-only roots. This is not necessary for garbage
    /// collection and is usually only performed as part of (de)serialization or
    /// heap verification.
    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
            visitor,
            root::kReadOnlyRootList,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).read_only_roots_)),
            rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).read_only_roots_.add(Self::kEntriesCount))),
        );
        ((**(visitor as *const *const RootVisitor_vtable)).Synchronize)(
            visitor,
            VisitorSynchronization::kReadOnlyRootList,
        );
    }

    pub unsafe fn VerifyNameForProtectorsPages(this: *const Self) {
        // The symbols and strings that can cause protector invalidation should
        // reside on the same page so we can do a fast range check.
        let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<BasePage>(
            BasePage::FromAddress((*this).first_name_for_protector()),
            BasePage::FromAddress((*this).last_name_for_protector()),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"BasePage::FromAddress(first_name_for_protector()) == BasePage::FromAddress(last_name_for_protector())"
        );
    }

    /// Uncompress pointers in the static roots table and store them into the
    /// actual roots table.
    pub unsafe fn InitFromStaticRootsTable(this: *mut Self, cage_base: usize) {
        let mut pos = root_index::kFirstReadOnlyRoot;
        while pos <= root_index::kLastReadOnlyRoot {
            let ptr = V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                crate::static_roots::AddressOf(pos),
            );
            *(*this).read_only_roots_.add(pos as usize) = ptr;
            op_inc(&raw mut pos);
        }
    }
}

/// Declare all the root indices.  This defines the root list order.
/// clang-format off
pub type RootIndex = u16;
pub mod root_index {
    pub const kUndefinedValue: u16 = 0;
    pub const kTheHoleValue: u16 = 1;
    pub const kNullValue: u16 = 2;
    pub const kTrueValue: u16 = 3;
    pub const kFalseValue: u16 = 4;
    pub const kempty_string: u16 = 5;
    pub const kprototype_string: u16 = 6;
    pub const kname_string: u16 = 7;
    pub const klength_string: u16 = 8;
    pub const kByteArrayMap: u16 = 9;
    pub const kFixedArrayMap: u16 = 10;
    pub const kFixedCOWArrayMap: u16 = 11;
    pub const kFixedDoubleArrayMap: u16 = 12;
    pub const kHashTableMap: u16 = 13;
    pub const kSymbolMap: u16 = 14;
    pub const kSeqOneByteStringMap: u16 = 15;
    pub const kInternalizedOneByteStringMap: u16 = 16;
    pub const kSharedFunctionInfoMap: u16 = 17;
    pub const kCellMap: u16 = 18;
    pub const kGlobalPropertyCellMap: u16 = 19;
    pub const kHeapNumberMap: u16 = 20;
    pub const kTransitionArrayMap: u16 = 21;
    pub const kPropertyArrayMap: u16 = 22;
    pub const kWeakFixedArrayMap: u16 = 23;
    pub const kEmptyEnumCache: u16 = 24;
    pub const kEmptyScopeInfo: u16 = 25;
    pub const kEmptyPropertyArray: u16 = 26;
    pub const kEmptyFixedArray: u16 = 27;
    pub const kEmptyDescriptorArray: u16 = 28;
    pub const kEmptyWeakArrayList: u16 = 29;
    pub const kInvalidPrototypeValidityCell: u16 = 30;
    pub const kManyClosuresCell: u16 = 31;
    pub const kArgumentsMarker: u16 = 32;
    pub const kException: u16 = 33;
    pub const kHashTableHoleValue: u16 = 34;
    pub const kOptimizedOut: u16 = 35;
    pub const kPromiseHoleValue: u16 = 36;
    pub const kPropertyCellHoleValue: u16 = 37;
    pub const kStaleRegister: u16 = 38;
    pub const kTerminationException: u16 = 39;
    pub const kTdzHoleValue: u16 = 40;
    pub const kUninitializedValue: u16 = 41;
    pub const kMetaMap: u16 = 42;
    pub const kWeakHomomorphicFixedArrayMap: u16 = 43;
    pub const kFreeSpaceMap: u16 = 44;
    pub const kOnePointerFillerMap: u16 = 45;
    pub const kTwoPointerFillerMap: u16 = 46;
    pub const kAccessorInfoMap: u16 = 47;
    pub const kArrayListMap: u16 = 48;
    pub const kBigIntMap: u16 = 49;
    pub const kClosureFeedbackCellArrayMap: u16 = 50;
    pub const kContextCellMap: u16 = 51;
    pub const kCoverageInfoMap: u16 = 52;
    pub const kDictionaryTemplateInfoMap: u16 = 53;
    pub const kDoubleStringCacheMap: u16 = 54;
    pub const kFeedbackMetadataArrayMap: u16 = 55;
    pub const kFeedbackVectorMap: u16 = 56;
    pub const kForeignMap: u16 = 57;
    pub const kHashSeedWrapperMap: u16 = 58;
    pub const kFunctionTemplateInfoMap: u16 = 59;
    pub const kGlobalDictionaryMap: u16 = 60;
    pub const kInterceptorInfoMap: u16 = 61;
    pub const kManyClosuresCellMap: u16 = 62;
    pub const kMegaDomHandlerMap: u16 = 63;
    pub const kModuleInfoMap: u16 = 64;
    pub const kNameDictionaryMap: u16 = 65;
    pub const kNameToIndexHashTableMap: u16 = 66;
    pub const kNoClosuresCellMap: u16 = 67;
    pub const kNumberDictionaryMap: u16 = 68;
    pub const kObjectBoilerplateDescriptionMap: u16 = 69;
    pub const kObjectTemplateInfoMap: u16 = 70;
    pub const kOneClosureCellMap: u16 = 71;
    pub const kOrderedHashMapMap: u16 = 72;
    pub const kOrderedHashSetMap: u16 = 73;
    pub const kOrderedNameDictionaryMap: u16 = 74;
    pub const kPreparseDataMap: u16 = 75;
    pub const kRegExpMatchInfoMap: u16 = 76;
    pub const kRegisteredSymbolTableMap: u16 = 77;
    pub const kScopeInfoMap: u16 = 78;
    pub const kScriptContextTableMap: u16 = 79;
    pub const kSloppyArgumentsElementsMap: u16 = 80;
    pub const kSimpleNameDictionaryMap: u16 = 81;
    pub const kSimpleNumberDictionaryMap: u16 = 82;
    pub const kSmallOrderedHashMapMap: u16 = 83;
    pub const kSmallOrderedHashSetMap: u16 = 84;
    pub const kSmallOrderedNameDictionaryMap: u16 = 85;
    pub const kSourceTextModuleMap: u16 = 86;
    pub const kSwissNameDictionaryMap: u16 = 87;
    pub const kSyntheticModuleMap: u16 = 88;
    pub const kWasmFuncRefMap: u16 = 89;
    pub const kWasmNullMap: u16 = 90;
    pub const kWasmResumeDataMap: u16 = 91;
    pub const kWasmContinuationObjectMap: u16 = 92;
    pub const kWasmStackObjectMap: u16 = 93;
    pub const kWasmTypeInfoMap: u16 = 94;
    pub const kWeakArrayListMap: u16 = 95;
    pub const kEphemeronHashTableMap: u16 = 96;
    pub const kEmbedderDataArrayMap: u16 = 97;
    pub const kWeakCellMap: u16 = 98;
    pub const kUninitializedHeapNumberMap: u16 = 99;
    pub const kAtomRegExpDataMap: u16 = 100;
    pub const kCodeMap: u16 = 101;
    pub const kDebugInfoMap: u16 = 102;
    pub const kInstructionStreamMap: u16 = 103;
    pub const kInterpreterDataMap: u16 = 104;
    pub const kIrRegExpDataMap: u16 = 105;
    pub const kProtectedFixedArrayMap: u16 = 106;
    pub const kProtectedWeakFixedArrayMap: u16 = 107;
    pub const kRegExpDataMap: u16 = 108;
    pub const kSharedFunctionInfoWrapperMap: u16 = 109;
    pub const kTrustedForeignMap: u16 = 110;
    pub const kTrustedWeakFixedArrayMap: u16 = 111;
    pub const kWasmCapiFunctionDataMap: u16 = 112;
    pub const kWasmDispatchTableMap: u16 = 113;
    pub const kWasmDispatchTableForImportsMap: u16 = 114;
    pub const kWasmExportedFunctionDataMap: u16 = 115;
    pub const kWasmImportDataMap: u16 = 116;
    pub const kWasmInternalFunctionMap: u16 = 117;
    pub const kWasmSuspenderObjectMap: u16 = 118;
    pub const kWasmTrustedInstanceDataMap: u16 = 119;
    pub const kBytecodeArrayMap: u16 = 120;
    pub const kTrustedByteArrayMap: u16 = 121;
    pub const kTrustedFixedArrayMap: u16 = 122;
    pub const kUncompiledDataWithoutPreparseDataMap: u16 = 123;
    pub const kUncompiledDataWithPreparseDataMap: u16 = 124;
    pub const kUncompiledDataWithoutPreparseDataWithJobMap: u16 = 125;
    pub const kUncompiledDataWithPreparseDataAndJobMap: u16 = 126;
    pub const kSeqTwoByteStringMap: u16 = 127;
    pub const kConsTwoByteStringMap: u16 = 128;
    pub const kConsOneByteStringMap: u16 = 129;
    pub const kThinTwoByteStringMap: u16 = 130;
    pub const kThinOneByteStringMap: u16 = 131;
    pub const kSlicedTwoByteStringMap: u16 = 132;
    pub const kSlicedOneByteStringMap: u16 = 133;
    pub const kExternalTwoByteStringMap: u16 = 134;
    pub const kExternalOneByteStringMap: u16 = 135;
    pub const kInternalizedTwoByteStringMap: u16 = 136;
    pub const kExternalInternalizedTwoByteStringMap: u16 = 137;
    pub const kExternalInternalizedOneByteStringMap: u16 = 138;
    pub const kUncachedExternalInternalizedTwoByteStringMap: u16 = 139;
    pub const kUncachedExternalInternalizedOneByteStringMap: u16 = 140;
    pub const kUncachedExternalTwoByteStringMap: u16 = 141;
    pub const kUncachedExternalOneByteStringMap: u16 = 142;
    pub const kSharedSeqOneByteStringMap: u16 = 143;
    pub const kSharedSeqTwoByteStringMap: u16 = 144;
    pub const kSharedExternalOneByteStringMap: u16 = 145;
    pub const kSharedExternalTwoByteStringMap: u16 = 146;
    pub const kSharedUncachedExternalOneByteStringMap: u16 = 147;
    pub const kSharedUncachedExternalTwoByteStringMap: u16 = 148;
    pub const kUndefinedMap: u16 = 149;
    pub const kNullMap: u16 = 150;
    pub const kBooleanMap: u16 = 151;
    pub const kHoleMap: u16 = 152;
    pub const kDescriptorArrayMap: u16 = 153;
    pub const kOnHeapBasicBlockProfilerDataMap: u16 = 154;
    pub const kTurbofanBitsetTypeMap: u16 = 155;
    pub const kTurbofanUnionTypeMap: u16 = 156;
    pub const kTurbofanRangeTypeMap: u16 = 157;
    pub const kTurbofanHeapConstantTypeMap: u16 = 158;
    pub const kTurbofanOtherNumberConstantTypeMap: u16 = 159;
    pub const kTurboshaftWord32RangeTypeMap: u16 = 160;
    pub const kTurboshaftWord32SetTypeMap: u16 = 161;
    pub const kTurboshaftWord64RangeTypeMap: u16 = 162;
    pub const kTurboshaftWord64SetTypeMap: u16 = 163;
    pub const kTurboshaftFloat64RangeTypeMap: u16 = 164;
    pub const kTurboshaftFloat64SetTypeMap: u16 = 165;
    pub const kSortStateMap: u16 = 166;
    pub const kWasmFastApiCallDataMap: u16 = 167;
    pub const kWasmStringViewIterMap: u16 = 168;
    pub const kEmptyByteArray: u16 = 169;
    pub const kEmptyObjectBoilerplateDescription: u16 = 170;
    pub const kEmptyArrayBoilerplateDescription: u16 = 171;
    pub const kEmptyClosureFeedbackCellArray: u16 = 172;
    pub const kEmptySlowElementDictionary: u16 = 173;
    pub const kEmptyOrderedHashMap: u16 = 174;
    pub const kEmptyOrderedHashSet: u16 = 175;
    pub const kEmptyFeedbackMetadata: u16 = 176;
    pub const kEmptyPropertyDictionary: u16 = 177;
    pub const kEmptyOrderedPropertyDictionary: u16 = 178;
    pub const kEmptySwissPropertyDictionary: u16 = 179;
    pub const kNoOpNamedInterceptorInfo: u16 = 180;
    pub const kNoOpIndexedInterceptorInfo: u16 = 181;
    pub const kEmptyArrayList: u16 = 182;
    pub const kEmptyWeakFixedArray: u16 = 183;
    pub const kNanValue: u16 = 184;
    pub const kUndefinedNanValue: u16 = 185;
    pub const kHoleNanValue: u16 = 186;
    pub const kInfinityValue: u16 = 187;
    pub const kMinusZeroValue: u16 = 188;
    pub const kMinusInfinityValue: u16 = 189;
    pub const kMaxSafeInteger: u16 = 190;
    pub const kMaxUInt32: u16 = 191;
    pub const kSmiMinValue: u16 = 192;
    pub const kSmiMaxValuePlusOne: u16 = 193;
    pub const kSelfReferenceMarker: u16 = 194;
    pub const kBasicBlockCountersMarker: u16 = 195;
    pub const kGlobalThisBindingScopeInfo: u16 = 196;
    pub const kEmptyFunctionScopeInfo: u16 = 197;
    pub const kNativeScopeInfo: u16 = 198;
    pub const kShadowRealmScopeInfo: u16 = 199;
    pub const kEmptySymbolTable: u16 = 200;
    pub const kUndefinedContextCell: u16 = 201;
    pub const kHashSeed: u16 = 202;
    pub const kPreallocatedNumberStringTable: u16 = 203;
    pub const kWasmNull: u16 = 204;
    pub const kenumerable_string: u16 = 205;
    pub const kconfigurable_string: u16 = 206;
    pub const kvalue_string: u16 = 207;
    pub const kwritable_string: u16 = 208;
    pub const kadoptText_string: u16 = 209;
    pub const kapproximatelySign_string: u16 = 210;
    pub const kbaseName_string: u16 = 211;
    pub const kaccounting_string: u16 = 212;
    pub const kbreakType_string: u16 = 213;
    pub const kcalendars_string: u16 = 214;
    pub const kcardinal_string: u16 = 215;
    pub const kcaseFirst_string: u16 = 216;
    pub const kceil_string: u16 = 217;
    pub const kcompare_string: u16 = 218;
    pub const kcollation_string: u16 = 219;
    pub const kcollations_string: u16 = 220;
    pub const kcompact_string: u16 = 221;
    pub const kcompactDisplay_string: u16 = 222;
    pub const kcurrency_string: u16 = 223;
    pub const kcurrencyDisplay_string: u16 = 224;
    pub const kcurrencySign_string: u16 = 225;
    pub const kdateStyle_string: u16 = 226;
    pub const kdateTimeField_string: u16 = 227;
    pub const kdayPeriod_string: u16 = 228;
    pub const kdaysDisplay_string: u16 = 229;
    pub const kdecimal_string: u16 = 230;
    pub const kdialect_string: u16 = 231;
    pub const kdigital_string: u16 = 232;
    pub const kendRange_string: u16 = 233;
    pub const kengineering_string: u16 = 234;
    pub const kexceptZero_string: u16 = 235;
    pub const kexpand_string: u16 = 236;
    pub const kexponentInteger_string: u16 = 237;
    pub const kexponentMinusSign_string: u16 = 238;
    pub const kexponentSeparator_string: u16 = 239;
    pub const kfallback_string: u16 = 240;
    pub const kfirst_string: u16 = 241;
    pub const kfirstDay_string: u16 = 242;
    pub const kfirstDayOfWeek_string: u16 = 243;
    pub const kfloor_string: u16 = 244;
    pub const kformat_string: u16 = 245;
    pub const kformatMatcher_string: u16 = 246;
    pub const kfraction_string: u16 = 247;
    pub const kfractionalDigits_string: u16 = 248;
    pub const kfractionalSecond_string: u16 = 249;
    pub const kfull_string: u16 = 250;
    pub const kgranularity_string: u16 = 251;
    pub const kgrapheme_string: u16 = 252;
    pub const kgroup_string: u16 = 253;
    pub const kh11_string: u16 = 254;
    pub const kh12_string: u16 = 255;
    pub const kh23_string: u16 = 256;
    pub const kh24_string: u16 = 257;
    pub const khalfCeil_string: u16 = 258;
    pub const khalfEven_string: u16 = 259;
    pub const khalfExpand_string: u16 = 260;
    pub const khalfFloor_string: u16 = 261;
    pub const khalfTrunc_string: u16 = 262;
    pub const khour12_string: u16 = 263;
    pub const khourCycle_string: u16 = 264;
    pub const khourCycles_string: u16 = 265;
    pub const khoursDisplay_string: u16 = 266;
    pub const kideo_string: u16 = 267;
    pub const kignorePunctuation_string: u16 = 268;
    pub const kInvalid_Date_string: u16 = 269;
    pub const kinteger_string: u16 = 270;
    pub const kisWordLike_string: u16 = 271;
    pub const kkana_string: u16 = 272;
    pub const klanguage_string: u16 = 273;
    pub const klanguageDisplay_string: u16 = 274;
    pub const klessPrecision_string: u16 = 275;
    pub const kletter_string: u16 = 276;
    pub const klist_string: u16 = 277;
    pub const kliteral_string: u16 = 278;
    pub const klocale_string: u16 = 279;
    pub const klocaleMatcher_string: u16 = 280;
    pub const kloose_string: u16 = 281;
    pub const klower_string: u16 = 282;
    pub const kltr_string: u16 = 283;
    pub const kmaximumFractionDigits_string: u16 = 284;
    pub const kmaximumSignificantDigits_string: u16 = 285;
    pub const kmicrosecondsDisplay_string: u16 = 286;
    pub const kmillisecondsDisplay_string: u16 = 287;
    pub const kmin2_string: u16 = 288;
    pub const kminimalDays_string: u16 = 289;
    pub const kminimumFractionDigits_string: u16 = 290;
    pub const kminimumIntegerDigits_string: u16 = 291;
    pub const kminimumSignificantDigits_string: u16 = 292;
    pub const kminus_0: u16 = 293;
    pub const kminusSign_string: u16 = 294;
    pub const kminutesDisplay_string: u16 = 295;
    pub const kmonthsDisplay_string: u16 = 296;
    pub const kmorePrecision_string: u16 = 297;
    pub const knan_string: u16 = 298;
    pub const knanosecondsDisplay_string: u16 = 299;
    pub const knarrowSymbol_string: u16 = 300;
    pub const knegative_string: u16 = 301;
    pub const knever_string: u16 = 302;
    pub const knone_string: u16 = 303;
    pub const knotation_string: u16 = 304;
    pub const knormal_string: u16 = 305;
    pub const knumberingSystem_string: u16 = 306;
    pub const knumberingSystems_string: u16 = 307;
    pub const knumeric_string: u16 = 308;
    pub const kordinal_string: u16 = 309;
    pub const kpercentSign_string: u16 = 310;
    pub const kplusSign_string: u16 = 311;
    pub const kquarter_string: u16 = 312;
    pub const kregion_string: u16 = 313;
    pub const krelatedYear_string: u16 = 314;
    pub const kroundingPriority_string: u16 = 315;
    pub const krtl_string: u16 = 316;
    pub const kscientific_string: u16 = 317;
    pub const ksecondsDisplay_string: u16 = 318;
    pub const ksegment_string: u16 = 319;
    pub const kSegmentIterator_string: u16 = 320;
    pub const kSegments_string: u16 = 321;
    pub const ksensitivity_string: u16 = 322;
    pub const ksep_string: u16 = 323;
    pub const kshared_string: u16 = 324;
    pub const ksignDisplay_string: u16 = 325;
    pub const kstandard_string: u16 = 326;
    pub const kstartRange_string: u16 = 327;
    pub const kstrict_string: u16 = 328;
    pub const kstripIfInteger_string: u16 = 329;
    pub const kstyle_string: u16 = 330;
    pub const kterm_string: u16 = 331;
    pub const ktextInfo_string: u16 = 332;
    pub const ktimeStyle_string: u16 = 333;
    pub const ktimeZones_string: u16 = 334;
    pub const ktrailingZeroDisplay_string: u16 = 335;
    pub const ktrunc_string: u16 = 336;
    pub const ktwo_digit_string: u16 = 337;
    pub const ktype_string: u16 = 338;
    pub const kunknown_string: u16 = 339;
    pub const kupper_string: u16 = 340;
    pub const kusage_string: u16 = 341;
    pub const kuseGrouping_string: u16 = 342;
    pub const kunitDisplay_string: u16 = 343;
    pub const kvariants_string: u16 = 344;
    pub const kweekday_string: u16 = 345;
    pub const kweekend_string: u16 = 346;
    pub const kweeksDisplay_string: u16 = 347;
    pub const kweekInfo_string: u16 = 348;
    pub const kyearName_string: u16 = 349;
    pub const kyearsDisplay_string: u16 = 350;
    pub const kascii_nul_string: u16 = 351;
    pub const kascii_soh_string: u16 = 352;
    pub const kascii_stx_string: u16 = 353;
    pub const kascii_etx_string: u16 = 354;
    pub const kascii_eot_string: u16 = 355;
    pub const kascii_enq_string: u16 = 356;
    pub const kascii_ack_string: u16 = 357;
    pub const kascii_bel_string: u16 = 358;
    pub const kascii_bs_string: u16 = 359;
    pub const kascii_ht_string: u16 = 360;
    pub const kascii_lf_string: u16 = 361;
    pub const kascii_vt_string: u16 = 362;
    pub const kascii_ff_string: u16 = 363;
    pub const kascii_cr_string: u16 = 364;
    pub const kascii_so_string: u16 = 365;
    pub const kascii_si_string: u16 = 366;
    pub const kascii_dle_string: u16 = 367;
    pub const kascii_dc1_string: u16 = 368;
    pub const kascii_dc2_string: u16 = 369;
    pub const kascii_dc3_string: u16 = 370;
    pub const kascii_dc4_string: u16 = 371;
    pub const kascii_nak_string: u16 = 372;
    pub const kascii_syn_string: u16 = 373;
    pub const kascii_etb_string: u16 = 374;
    pub const kascii_can_string: u16 = 375;
    pub const kascii_em_string: u16 = 376;
    pub const kascii_sub_string: u16 = 377;
    pub const kascii_esc_string: u16 = 378;
    pub const kascii_fs_string: u16 = 379;
    pub const kascii_gs_string: u16 = 380;
    pub const kascii_rs_string: u16 = 381;
    pub const kascii_us_string: u16 = 382;
    pub const kspace_string: u16 = 383;
    pub const kexclamation_mark_string: u16 = 384;
    pub const kdouble_quotes_string: u16 = 385;
    pub const khash_string: u16 = 386;
    pub const kdollar_string: u16 = 387;
    pub const kpercent_sign_string: u16 = 388;
    pub const kampersand_string: u16 = 389;
    pub const ksingle_quote_string: u16 = 390;
    pub const kopen_parenthesis_string: u16 = 391;
    pub const kclose_parenthesis_string: u16 = 392;
    pub const kasterisk_string: u16 = 393;
    pub const kplus_string: u16 = 394;
    pub const kcomma_string: u16 = 395;
    pub const kminus_string: u16 = 396;
    pub const kdot_string: u16 = 397;
    pub const kslash_string: u16 = 398;
    pub const kzero_string: u16 = 399;
    pub const kone_string: u16 = 400;
    pub const ktwo_string: u16 = 401;
    pub const kthree_string: u16 = 402;
    pub const kfour_string: u16 = 403;
    pub const kfive_string: u16 = 404;
    pub const ksix_string: u16 = 405;
    pub const kseven_string: u16 = 406;
    pub const keight_string: u16 = 407;
    pub const knine_string: u16 = 408;
    pub const kcolon_string: u16 = 409;
    pub const ksemicolon_string: u16 = 410;
    pub const kless_than_string: u16 = 411;
    pub const kequals_string: u16 = 412;
    pub const kgreater_than_string: u16 = 413;
    pub const kquestion_mark_string: u16 = 414;
    pub const kat_sign_string: u16 = 415;
    pub const kA_string: u16 = 416;
    pub const kB_string: u16 = 417;
    pub const kC_string: u16 = 418;
    pub const kD_string: u16 = 419;
    pub const kE_string: u16 = 420;
    pub const kF_string: u16 = 421;
    pub const kG_string: u16 = 422;
    pub const kH_string: u16 = 423;
    pub const kI_string: u16 = 424;
    pub const kJ_string: u16 = 425;
    pub const kK_string: u16 = 426;
    pub const kL_string: u16 = 427;
    pub const kM_string: u16 = 428;
    pub const kN_string: u16 = 429;
    pub const kO_string: u16 = 430;
    pub const kP_string: u16 = 431;
    pub const kQ_string: u16 = 432;
    pub const kR_string: u16 = 433;
    pub const kS_string: u16 = 434;
    pub const kT_string: u16 = 435;
    pub const kU_string: u16 = 436;
    pub const kV_string: u16 = 437;
    pub const kW_string: u16 = 438;
    pub const kX_string: u16 = 439;
    pub const kY_string: u16 = 440;
    pub const kZ_string: u16 = 441;
    pub const kopen_bracket_string: u16 = 442;
    pub const kbackslash_string: u16 = 443;
    pub const kclose_bracket_string: u16 = 444;
    pub const kcaret_string: u16 = 445;
    pub const kunderscore_string: u16 = 446;
    pub const kbacktick_string: u16 = 447;
    pub const ka_string: u16 = 448;
    pub const kb_string: u16 = 449;
    pub const kc_string: u16 = 450;
    pub const kd_string: u16 = 451;
    pub const ke_string: u16 = 452;
    pub const kf_string: u16 = 453;
    pub const kg_string: u16 = 454;
    pub const kh_string: u16 = 455;
    pub const ki_string: u16 = 456;
    pub const kj_string: u16 = 457;
    pub const kk_string: u16 = 458;
    pub const kl_string: u16 = 459;
    pub const km_string: u16 = 460;
    pub const kn_string: u16 = 461;
    pub const ko_string: u16 = 462;
    pub const kp_string: u16 = 463;
    pub const kq_string: u16 = 464;
    pub const kr_string: u16 = 465;
    pub const ks_string: u16 = 466;
    pub const kt_string: u16 = 467;
    pub const ku_string: u16 = 468;
    pub const kv_string: u16 = 469;
    pub const kw_string: u16 = 470;
    pub const kx_string: u16 = 471;
    pub const ky_string: u16 = 472;
    pub const kz_string: u16 = 473;
    pub const kopen_brace_string: u16 = 474;
    pub const kpipe_string: u16 = 475;
    pub const kclose_brace_string: u16 = 476;
    pub const ktilde_string: u16 = 477;
    pub const kascii_del_string: u16 = 478;
    pub const klatin1_80_string: u16 = 479;
    pub const klatin1_81_string: u16 = 480;
    pub const klatin1_82_string: u16 = 481;
    pub const klatin1_83_string: u16 = 482;
    pub const klatin1_84_string: u16 = 483;
    pub const klatin1_85_string: u16 = 484;
    pub const klatin1_86_string: u16 = 485;
    pub const klatin1_87_string: u16 = 486;
    pub const klatin1_88_string: u16 = 487;
    pub const klatin1_89_string: u16 = 488;
    pub const klatin1_8a_string: u16 = 489;
    pub const klatin1_8b_string: u16 = 490;
    pub const klatin1_8c_string: u16 = 491;
    pub const klatin1_8d_string: u16 = 492;
    pub const klatin1_8e_string: u16 = 493;
    pub const klatin1_8f_string: u16 = 494;
    pub const klatin1_90_string: u16 = 495;
    pub const klatin1_91_string: u16 = 496;
    pub const klatin1_92_string: u16 = 497;
    pub const klatin1_93_string: u16 = 498;
    pub const klatin1_94_string: u16 = 499;
    pub const klatin1_95_string: u16 = 500;
    pub const klatin1_96_string: u16 = 501;
    pub const klatin1_97_string: u16 = 502;
    pub const klatin1_98_string: u16 = 503;
    pub const klatin1_99_string: u16 = 504;
    pub const klatin1_9a_string: u16 = 505;
    pub const klatin1_9b_string: u16 = 506;
    pub const klatin1_9c_string: u16 = 507;
    pub const klatin1_9d_string: u16 = 508;
    pub const klatin1_9e_string: u16 = 509;
    pub const klatin1_9f_string: u16 = 510;
    pub const klatin1_a0_string: u16 = 511;
    pub const klatin1_a1_string: u16 = 512;
    pub const klatin1_a2_string: u16 = 513;
    pub const klatin1_a3_string: u16 = 514;
    pub const klatin1_a4_string: u16 = 515;
    pub const klatin1_a5_string: u16 = 516;
    pub const klatin1_a6_string: u16 = 517;
    pub const klatin1_a7_string: u16 = 518;
    pub const klatin1_a8_string: u16 = 519;
    pub const klatin1_a9_string: u16 = 520;
    pub const klatin1_aa_string: u16 = 521;
    pub const klatin1_ab_string: u16 = 522;
    pub const klatin1_ac_string: u16 = 523;
    pub const klatin1_ad_string: u16 = 524;
    pub const klatin1_ae_string: u16 = 525;
    pub const klatin1_af_string: u16 = 526;
    pub const klatin1_b0_string: u16 = 527;
    pub const klatin1_b1_string: u16 = 528;
    pub const klatin1_b2_string: u16 = 529;
    pub const klatin1_b3_string: u16 = 530;
    pub const klatin1_b4_string: u16 = 531;
    pub const klatin1_b5_string: u16 = 532;
    pub const klatin1_b6_string: u16 = 533;
    pub const klatin1_b7_string: u16 = 534;
    pub const klatin1_b8_string: u16 = 535;
    pub const klatin1_b9_string: u16 = 536;
    pub const klatin1_ba_string: u16 = 537;
    pub const klatin1_bb_string: u16 = 538;
    pub const klatin1_bc_string: u16 = 539;
    pub const klatin1_bd_string: u16 = 540;
    pub const klatin1_be_string: u16 = 541;
    pub const klatin1_bf_string: u16 = 542;
    pub const klatin1_c0_string: u16 = 543;
    pub const klatin1_c1_string: u16 = 544;
    pub const klatin1_c2_string: u16 = 545;
    pub const klatin1_c3_string: u16 = 546;
    pub const klatin1_c4_string: u16 = 547;
    pub const klatin1_c5_string: u16 = 548;
    pub const klatin1_c6_string: u16 = 549;
    pub const klatin1_c7_string: u16 = 550;
    pub const klatin1_c8_string: u16 = 551;
    pub const klatin1_c9_string: u16 = 552;
    pub const klatin1_ca_string: u16 = 553;
    pub const klatin1_cb_string: u16 = 554;
    pub const klatin1_cc_string: u16 = 555;
    pub const klatin1_cd_string: u16 = 556;
    pub const klatin1_ce_string: u16 = 557;
    pub const klatin1_cf_string: u16 = 558;
    pub const klatin1_d0_string: u16 = 559;
    pub const klatin1_d1_string: u16 = 560;
    pub const klatin1_d2_string: u16 = 561;
    pub const klatin1_d3_string: u16 = 562;
    pub const klatin1_d4_string: u16 = 563;
    pub const klatin1_d5_string: u16 = 564;
    pub const klatin1_d6_string: u16 = 565;
    pub const klatin1_d7_string: u16 = 566;
    pub const klatin1_d8_string: u16 = 567;
    pub const klatin1_d9_string: u16 = 568;
    pub const klatin1_da_string: u16 = 569;
    pub const klatin1_db_string: u16 = 570;
    pub const klatin1_dc_string: u16 = 571;
    pub const klatin1_dd_string: u16 = 572;
    pub const klatin1_de_string: u16 = 573;
    pub const klatin1_df_string: u16 = 574;
    pub const klatin1_e0_string: u16 = 575;
    pub const klatin1_e1_string: u16 = 576;
    pub const klatin1_e2_string: u16 = 577;
    pub const klatin1_e3_string: u16 = 578;
    pub const klatin1_e4_string: u16 = 579;
    pub const klatin1_e5_string: u16 = 580;
    pub const klatin1_e6_string: u16 = 581;
    pub const klatin1_e7_string: u16 = 582;
    pub const klatin1_e8_string: u16 = 583;
    pub const klatin1_e9_string: u16 = 584;
    pub const klatin1_ea_string: u16 = 585;
    pub const klatin1_eb_string: u16 = 586;
    pub const klatin1_ec_string: u16 = 587;
    pub const klatin1_ed_string: u16 = 588;
    pub const klatin1_ee_string: u16 = 589;
    pub const klatin1_ef_string: u16 = 590;
    pub const klatin1_f0_string: u16 = 591;
    pub const klatin1_f1_string: u16 = 592;
    pub const klatin1_f2_string: u16 = 593;
    pub const klatin1_f3_string: u16 = 594;
    pub const klatin1_f4_string: u16 = 595;
    pub const klatin1_f5_string: u16 = 596;
    pub const klatin1_f6_string: u16 = 597;
    pub const klatin1_f7_string: u16 = 598;
    pub const klatin1_f8_string: u16 = 599;
    pub const klatin1_f9_string: u16 = 600;
    pub const klatin1_fa_string: u16 = 601;
    pub const klatin1_fb_string: u16 = 602;
    pub const klatin1_fc_string: u16 = 603;
    pub const klatin1_fd_string: u16 = 604;
    pub const klatin1_fe_string: u16 = 605;
    pub const klatin1_ff_string: u16 = 606;
    pub const kadd_string: u16 = 607;
    pub const kAggregateError_string: u16 = 608;
    pub const kalphabet_string: u16 = 609;
    pub const kalways_string: u16 = 610;
    pub const kanonymous_string: u16 = 611;
    pub const kapply_string: u16 = 612;
    pub const kArguments_string: u16 = 613;
    pub const karguments_string: u16 = 614;
    pub const karguments_to_string: u16 = 615;
    pub const kArray_string: u16 = 616;
    pub const karray_to_string: u16 = 617;
    pub const kArrayBuffer_string: u16 = 618;
    pub const kArrayIterator_string: u16 = 619;
    pub const kas_string: u16 = 620;
    pub const kassert_string: u16 = 621;
    pub const kasync_string: u16 = 622;
    pub const kauto_string: u16 = 623;
    pub const kBigInt64Array_string: u16 = 624;
    pub const kBigInt_string: u16 = 625;
    pub const kbigint_string: u16 = 626;
    pub const kBigUint64Array_string: u16 = 627;
    pub const kbind_string: u16 = 628;
    pub const kblank_string: u16 = 629;
    pub const kBoolean_string: u16 = 630;
    pub const kboolean_string: u16 = 631;
    pub const kboolean_to_string: u16 = 632;
    pub const kbound__string: u16 = 633;
    pub const kbuffer_string: u16 = 634;
    pub const kbyte_length_string: u16 = 635;
    pub const kbyte_offset_string: u16 = 636;
    pub const kcalendar_string: u16 = 637;
    pub const kcalendarId_string: u16 = 638;
    pub const kcalendarName_string: u16 = 639;
    pub const kcallee_string: u16 = 640;
    pub const kcaller_string: u16 = 641;
    pub const kcause_string: u16 = 642;
    pub const kcharacter_string: u16 = 643;
    pub const kcode_string: u16 = 644;
    pub const kcolumn_string: u16 = 645;
    pub const kCompileError_string: u16 = 646;
    pub const kcomputed_string: u16 = 647;
    pub const kconjunction_string: u16 = 648;
    pub const kconsole_string: u16 = 649;
    pub const kconstrain_string: u16 = 650;
    pub const kconstruct_string: u16 = 651;
    pub const kcurrent_string: u16 = 652;
    pub const kDate_string: u16 = 653;
    pub const kdate_to_string: u16 = 654;
    pub const kdateAdd_string: u16 = 655;
    pub const kdateFromFields_string: u16 = 656;
    pub const kdateUntil_string: u16 = 657;
    pub const kday_string: u16 = 658;
    pub const kdayOfWeek_string: u16 = 659;
    pub const kdayOfYear_string: u16 = 660;
    pub const kdays_string: u16 = 661;
    pub const kdaysInMonth_string: u16 = 662;
    pub const kdaysInWeek_string: u16 = 663;
    pub const kdaysInYear_string: u16 = 664;
    pub const kdefault_string: u16 = 665;
    pub const kdefer_string: u16 = 666;
    pub const kDeferred_Module_string: u16 = 667;
    pub const kdefineProperty_string: u16 = 668;
    pub const kdeleteProperty_string: u16 = 669;
    pub const kdetached_string: u16 = 670;
    pub const kdirection_string: u16 = 671;
    pub const kdisambiguation_string: u16 = 672;
    pub const kdisjunction_string: u16 = 673;
    pub const kdisposed_string: u16 = 674;
    pub const kdone_string: u16 = 675;
    pub const kdot_brand_string: u16 = 676;
    pub const kdot_catch_string: u16 = 677;
    pub const kdot_default_string: u16 = 678;
    pub const kdot_for_string: u16 = 679;
    pub const kdot_generator_object_string: u16 = 680;
    pub const kdot_home_object_string: u16 = 681;
    pub const kdot_new_target_string: u16 = 682;
    pub const kdot_repl_result_string: u16 = 683;
    pub const kdot_result_string: u16 = 684;
    pub const kdot_static_home_object_string: u16 = 685;
    pub const kdot_switch_tag_string: u16 = 686;
    pub const kdot_this_function_string: u16 = 687;
    pub const kdotAll_string: u16 = 688;
    pub const kelement_string: u16 = 689;
    pub const kepochMilliseconds_string: u16 = 690;
    pub const kepochNanoseconds_string: u16 = 691;
    pub const kera_string: u16 = 692;
    pub const keraYear_string: u16 = 693;
    pub const kError_string: u16 = 694;
    pub const kerror_string: u16 = 695;
    pub const kerror_to_string: u16 = 696;
    pub const kerrors_string: u16 = 697;
    pub const keval_string: u16 = 698;
    pub const kEvalError_string: u16 = 699;
    pub const kexception_string: u16 = 700;
    pub const kexec_string: u16 = 701;
    pub const kfalse_string: u16 = 702;
    pub const kfields_string: u16 = 703;
    pub const kFinalizationRegistry_string: u16 = 704;
    pub const kflags_string: u16 = 705;
    pub const kFloat16Array_string: u16 = 706;
    pub const kFloat32Array_string: u16 = 707;
    pub const kFloat64Array_string: u16 = 708;
    pub const kfractionalSecondDigits_string: u16 = 709;
    pub const kfrom_string: u16 = 710;
    pub const kfunction_native_code_string: u16 = 711;
    pub const kFunction_prototype_apply_string: u16 = 712;
    pub const kFunction_prototype_call_string: u16 = 713;
    pub const kFunction_string: u16 = 714;
    pub const kfunction_string: u16 = 715;
    pub const kfunction_to_string: u16 = 716;
    pub const kGenerator_string: u16 = 717;
    pub const kget_space_string: u16 = 718;
    pub const kget_string: u16 = 719;
    pub const kgetOffsetNanosecondsFor_string: u16 = 720;
    pub const kgetOwnPropertyDescriptor_string: u16 = 721;
    pub const kgetPossibleInstantsFor_string: u16 = 722;
    pub const kgetPrototypeOf_string: u16 = 723;
    pub const kgetTimeZoneTransition_string: u16 = 724;
    pub const kglobal_string: u16 = 725;
    pub const kglobalThis_string: u16 = 726;
    pub const kgroups_string: u16 = 727;
    pub const kgrowable_string: u16 = 728;
    pub const khas_string: u16 = 729;
    pub const khasIndices_string: u16 = 730;
    pub const khour_string: u16 = 731;
    pub const khours_string: u16 = 732;
    pub const khoursInDay_string: u16 = 733;
    pub const kid_string: u16 = 734;
    pub const kignoreCase_string: u16 = 735;
    pub const killegal_access_string: u16 = 736;
    pub const killegal_argument_string: u16 = 737;
    pub const kimmutable_string: u16 = 738;
    pub const kindex_string: u16 = 739;
    pub const kindices_string: u16 = 740;
    pub const kInfinity_string: u16 = 741;
    pub const kinfinity_string: u16 = 742;
    pub const kinLeapYear_string: u16 = 743;
    pub const kinput_string: u16 = 744;
    pub const kinstance_members_initializer_string: u16 = 745;
    pub const kInt16Array_string: u16 = 746;
    pub const kInt32Array_string: u16 = 747;
    pub const kInt8Array_string: u16 = 748;
    pub const kisExtensible_string: u16 = 749;
    pub const kiso8601_string: u16 = 750;
    pub const kisoDay_string: u16 = 751;
    pub const kisoHour_string: u16 = 752;
    pub const kisoMicrosecond_string: u16 = 753;
    pub const kisoMillisecond_string: u16 = 754;
    pub const kisoMinute_string: u16 = 755;
    pub const kisoMonth_string: u16 = 756;
    pub const kisoNanosecond_string: u16 = 757;
    pub const kisoSecond_string: u16 = 758;
    pub const kisoYear_string: u16 = 759;
    pub const kIterator_string: u16 = 760;
    pub const kjsMemoryEstimate_string: u16 = 761;
    pub const kjsMemoryRange_string: u16 = 762;
    pub const kkeys_string: u16 = 763;
    pub const klargestUnit_string: u16 = 764;
    pub const klast_chunk_handling_string: u16 = 765;
    pub const klastIndex_string: u16 = 766;
    pub const klet_string: u16 = 767;
    pub const kline_string: u16 = 768;
    pub const klinear_string: u16 = 769;
    pub const kLinkError_string: u16 = 770;
    pub const klong_string: u16 = 771;
    pub const kMap_string: u16 = 772;
    pub const kMapIterator_string: u16 = 773;
    pub const kmax_byte_length_string: u16 = 774;
    pub const kmedium_string: u16 = 775;
    pub const kmergeFields_string: u16 = 776;
    pub const kmessage_string: u16 = 777;
    pub const kmeta_string: u16 = 778;
    pub const kmicrosecond_string: u16 = 779;
    pub const kmicroseconds_string: u16 = 780;
    pub const kmillisecond_string: u16 = 781;
    pub const kmilliseconds_string: u16 = 782;
    pub const kminus_Infinity_string: u16 = 783;
    pub const kminute_string: u16 = 784;
    pub const kminutes_string: u16 = 785;
    pub const kModule_string: u16 = 786;
    pub const kmonth_string: u16 = 787;
    pub const kmonthCode_string: u16 = 788;
    pub const kmonthDayFromFields_string: u16 = 789;
    pub const kmonths_string: u16 = 790;
    pub const kmonthsInYear_string: u16 = 791;
    pub const kmultiline_string: u16 = 792;
    pub const kNaN_string: u16 = 793;
    pub const knanosecond_string: u16 = 794;
    pub const knanoseconds_string: u16 = 795;
    pub const knarrow_string: u16 = 796;
    pub const knative_string: u16 = 797;
    pub const kNFC_string: u16 = 798;
    pub const kNFD_string: u16 = 799;
    pub const kNFKC_string: u16 = 800;
    pub const kNFKD_string: u16 = 801;
    pub const knot_equal_string: u16 = 802;
    pub const knull_string: u16 = 803;
    pub const knull_to_string: u16 = 804;
    pub const kNumber_string: u16 = 805;
    pub const knumber_string: u16 = 806;
    pub const knumber_to_string: u16 = 807;
    pub const kObject_prototype_string: u16 = 808;
    pub const kObject_string: u16 = 809;
    pub const kobject_string: u16 = 810;
    pub const kobject_to_string: u16 = 811;
    pub const koffset_string: u16 = 812;
    pub const koffsetNanoseconds_string: u16 = 813;
    pub const kok_string: u16 = 814;
    pub const kother_string: u16 = 815;
    pub const koverflow_string: u16 = 816;
    pub const kownKeys_string: u16 = 817;
    pub const kpercent_string: u16 = 818;
    pub const kplainDate_string: u16 = 819;
    pub const kplainTime_string: u16 = 820;
    pub const kposition_string: u16 = 821;
    pub const kpreventExtensions_string: u16 = 822;
    pub const kprivate_constructor_string: u16 = 823;
    pub const kPromise_string: u16 = 824;
    pub const kpromise_string: u16 = 825;
    pub const kproto_string: u16 = 826;
    pub const kproxy_string: u16 = 827;
    pub const kProxy_string: u16 = 828;
    pub const kquery_colon_string: u16 = 829;
    pub const kRangeError_string: u16 = 830;
    pub const kraw_json_string: u16 = 831;
    pub const kraw_string: u16 = 832;
    pub const kread_string: u16 = 833;
    pub const kReferenceError_string: u16 = 834;
    pub const kReflectGet_string: u16 = 835;
    pub const kReflectHas_string: u16 = 836;
    pub const kRegExp_string: u16 = 837;
    pub const kregexp_to_string: u16 = 838;
    pub const kreject_string: u16 = 839;
    pub const krelativeTo_string: u16 = 840;
    pub const kresizable_string: u16 = 841;
    pub const kResizableArrayBuffer_string: u16 = 842;
    pub const kreturn_string: u16 = 843;
    pub const krevoke_string: u16 = 844;
    pub const kroundingIncrement_string: u16 = 845;
    pub const kroundingMode_string: u16 = 846;
    pub const kRuntimeError_string: u16 = 847;
    pub const kScript_string: u16 = 848;
    pub const kscript_string: u16 = 849;
    pub const ksecond_string: u16 = 850;
    pub const kseconds_string: u16 = 851;
    pub const ksentence_string: u16 = 852;
    pub const kset_space_string: u16 = 853;
    pub const kSet_string: u16 = 854;
    pub const kset_string: u16 = 855;
    pub const kSetIterator_string: u16 = 856;
    pub const ksetPrototypeOf_string: u16 = 857;
    pub const kShadowRealm_string: u16 = 858;
    pub const kSharedArrayBuffer_string: u16 = 859;
    pub const kshort_string: u16 = 860;
    pub const ksign_string: u16 = 861;
    pub const ksize_string: u16 = 862;
    pub const ksmallestUnit_string: u16 = 863;
    pub const ksource_string: u16 = 864;
    pub const ksourceText_string: u16 = 865;
    pub const kstack_string: u16 = 866;
    pub const kstackTraceLimit_string: u16 = 867;
    pub const kstatic_initializer_string: u16 = 868;
    pub const ksticky_string: u16 = 869;
    pub const kString_string: u16 = 870;
    pub const kstring_string: u16 = 871;
    pub const kstring_to_string: u16 = 872;
    pub const ksuppressed_string: u16 = 873;
    pub const kSuppressedError_string: u16 = 874;
    pub const kSuspendError_string: u16 = 875;
    pub const kSymbol_iterator_string: u16 = 876;
    pub const kSymbol_match_all_string: u16 = 877;
    pub const kSymbol_replace_string: u16 = 878;
    pub const ksymbol_species_string: u16 = 879;
    pub const kSymbol_species_string: u16 = 880;
    pub const kSymbol_split_string: u16 = 881;
    pub const kSymbol_string: u16 = 882;
    pub const ksymbol_string: u16 = 883;
    pub const kSyntaxError_string: u16 = 884;
    pub const ktarget_string: u16 = 885;
    pub const kthis_string: u16 = 886;
    pub const kthrow_string: u16 = 887;
    pub const ktimed_out_string: u16 = 888;
    pub const ktimeZone_string: u16 = 889;
    pub const ktimeZoneId_string: u16 = 890;
    pub const ktimeZoneName_string: u16 = 891;
    pub const ktoJSON_string: u16 = 892;
    pub const ktoString_string: u16 = 893;
    pub const ktotal_string: u16 = 894;
    pub const ktrue_string: u16 = 895;
    pub const kTypedArrayLength_string: u16 = 896;
    pub const kTypeError_string: u16 = 897;
    pub const kUint16Array_string: u16 = 898;
    pub const kUint32Array_string: u16 = 899;
    pub const kUint8Array_string: u16 = 900;
    pub const kUint8ClampedArray_string: u16 = 901;
    pub const kundefined_string: u16 = 902;
    pub const kundefined_to_string: u16 = 903;
    pub const kunicode_string: u16 = 904;
    pub const kunicodeSets_string: u16 = 905;
    pub const kunit_string: u16 = 906;
    pub const kURIError_string: u16 = 907;
    pub const kUTC_string: u16 = 908;
    pub const kWeakMap_string: u16 = 909;
    pub const kWeakRef_string: u16 = 910;
    pub const kWeakSet_string: u16 = 911;
    pub const kWebAssemblyException_string: u16 = 912;
    pub const kWebAssemblyModule_string: u16 = 913;
    pub const kweek_string: u16 = 914;
    pub const kweekOfYear_string: u16 = 915;
    pub const kweeks_string: u16 = 916;
    pub const kwith_string: u16 = 917;
    pub const kword_string: u16 = 918;
    pub const kwritten_string: u16 = 919;
    pub const kyear_string: u16 = 920;
    pub const kyearMonthFromFields_string: u16 = 921;
    pub const kyearOfWeek_string: u16 = 922;
    pub const kyears_string: u16 = 923;
    pub const knot_mapped_symbol: u16 = 924;
    pub const kuninitialized_symbol: u16 = 925;
    pub const kmegamorphic_symbol: u16 = 926;
    pub const kelements_transition_symbol: u16 = 927;
    pub const kmega_dom_symbol: u16 = 928;
    pub const karray_buffer_wasm_memory_symbol: u16 = 929;
    pub const kcall_site_info_symbol: u16 = 930;
    pub const kclass_fields_symbol: u16 = 931;
    pub const kclass_positions_symbol: u16 = 932;
    pub const kdetached_symbol: u16 = 933;
    pub const kerror_end_pos_symbol: u16 = 934;
    pub const kerror_message_symbol: u16 = 935;
    pub const kerror_script_symbol: u16 = 936;
    pub const kerror_stack_symbol: u16 = 937;
    pub const kerror_start_pos_symbol: u16 = 938;
    pub const kfrozen_symbol: u16 = 939;
    pub const kinterpreter_trampoline_symbol: u16 = 940;
    pub const knative_context_index_symbol: u16 = 941;
    pub const knonextensible_symbol: u16 = 942;
    pub const kpromise_debug_message_symbol: u16 = 943;
    pub const kpromise_forwarding_handler_symbol: u16 = 944;
    pub const kpromise_handled_by_symbol: u16 = 945;
    pub const kpromise_awaited_by_symbol: u16 = 946;
    pub const kregexp_result_regexp_input_symbol: u16 = 947;
    pub const kregexp_result_regexp_last_index_symbol: u16 = 948;
    pub const ksealed_symbol: u16 = 949;
    pub const ktemplate_literal_function_literal_id_symbol: u16 = 950;
    pub const ktemplate_literal_slot_id_symbol: u16 = 951;
    pub const kwasm_cross_instance_call_symbol: u16 = 952;
    pub const kwasm_exception_tag_symbol: u16 = 953;
    pub const kwasm_exception_values_symbol: u16 = 954;
    pub const kwasm_uncatchable_symbol: u16 = 955;
    pub const kwasm_debug_proxy_cache_symbol: u16 = 956;
    pub const kwasm_debug_proxy_names_symbol: u16 = 957;
    pub const kasync_iterator_symbol: u16 = 958;
    pub const kintl_fallback_symbol: u16 = 959;
    pub const kmatch_symbol: u16 = 960;
    pub const ksearch_symbol: u16 = 961;
    pub const kunscopables_symbol: u16 = 962;
    pub const kdispose_symbol: u16 = 963;
    pub const kasync_dispose_symbol: u16 = 964;
    pub const khas_instance_symbol: u16 = 965;
    pub const kto_string_tag_symbol: u16 = 966;
    pub const kPromiseFulfillReactionJobTaskMap: u16 = 967;
    pub const kPromiseRejectReactionJobTaskMap: u16 = 968;
    pub const kAsyncResumeTaskMap: u16 = 969;
    pub const kCallableTaskMap: u16 = 970;
    pub const kCallbackTaskMap: u16 = 971;
    pub const kPromiseResolveThenableJobTaskMap: u16 = 972;
    pub const kAccessCheckInfoMap: u16 = 973;
    pub const kAccessorPairMap: u16 = 974;
    pub const kAliasedArgumentsEntryMap: u16 = 975;
    pub const kArrayBoilerplateDescriptionMap: u16 = 976;
    pub const kAsyncGeneratorRequestMap: u16 = 977;
    pub const kBreakPointMap: u16 = 978;
    pub const kBreakPointInfoMap: u16 = 979;
    pub const kBytecodeWrapperMap: u16 = 980;
    pub const kCallSiteInfoMap: u16 = 981;
    pub const kClassBoilerplateMap: u16 = 982;
    pub const kClassPositionsMap: u16 = 983;
    pub const kCodeWrapperMap: u16 = 984;
    pub const kDebugScriptScopeInfoMap: u16 = 985;
    pub const kEnumCacheMap: u16 = 986;
    pub const kErrorStackDataMap: u16 = 987;
    pub const kForInEnumeratorHolderMap: u16 = 988;
    pub const kFunctionTemplateRareDataMap: u16 = 989;
    pub const kModuleRequestMap: u16 = 990;
    pub const kPromiseCapabilityMap: u16 = 991;
    pub const kPromiseReactionMap: u16 = 992;
    pub const kPropertyDescriptorObjectMap: u16 = 993;
    pub const kPrototypeInfoMap: u16 = 994;
    pub const kPrototypeSharedClosureInfoMap: u16 = 995;
    pub const kRegExpBoilerplateDescriptionMap: u16 = 996;
    pub const kRegExpDataWrapperMap: u16 = 997;
    pub const kScriptMap: u16 = 998;
    pub const kScriptOrModuleMap: u16 = 999;
    pub const kSourceTextModuleInfoEntryMap: u16 = 1000;
    pub const kStackFrameInfoMap: u16 = 1001;
    pub const kStackTraceInfoMap: u16 = 1002;
    pub const kTemplateObjectDescriptionMap: u16 = 1003;
    pub const kTuple2Map: u16 = 1004;
    pub const kWasmExceptionTagMap: u16 = 1005;
    pub const kAllocationSiteMap: u16 = 1006;
    pub const kconstructor_string: u16 = 1007;
    pub const knext_string: u16 = 1008;
    pub const kresolve_string: u16 = 1009;
    pub const kthen_string: u16 = 1010;
    pub const kvalueOf_string: u16 = 1011;
    pub const kiterator_symbol: u16 = 1012;
    pub const kmatch_all_symbol: u16 = 1013;
    pub const kreplace_symbol: u16 = 1014;
    pub const kspecies_symbol: u16 = 1015;
    pub const ksplit_symbol: u16 = 1016;
    pub const kto_primitive_symbol: u16 = 1017;
    pub const kis_concat_spreadable_symbol: u16 = 1018;
    pub const kLoadHandler1Map: u16 = 1019;
    pub const kLoadHandler2Map: u16 = 1020;
    pub const kLoadHandler3Map: u16 = 1021;
    pub const kLoadHandler4Map: u16 = 1022;
    pub const kLoadHandler5Map: u16 = 1023;
    pub const kStoreHandler0Map: u16 = 1024;
    pub const kStoreHandler1Map: u16 = 1025;
    pub const kStoreHandler2Map: u16 = 1026;
    pub const kStoreHandler3Map: u16 = 1027;
    pub const kExternalMap: u16 = 1028;
    pub const kJSMessageObjectMap: u16 = 1029;
    pub const kCppHeapExternalMap: u16 = 1030;
    pub const kCppGCManagedBaseMap: u16 = 1031;
    pub const kArgumentsIteratorAccessor: u16 = 1032;
    pub const kArrayLengthAccessor: u16 = 1033;
    pub const kBoundFunctionLengthAccessor: u16 = 1034;
    pub const kBoundFunctionNameAccessor: u16 = 1035;
    pub const kFunctionNameAccessor: u16 = 1036;
    pub const kFunctionLengthAccessor: u16 = 1037;
    pub const kFunctionPrototypeAccessor: u16 = 1038;
    pub const kModuleNamespaceEntryAccessor: u16 = 1039;
    pub const kStringLengthAccessor: u16 = 1040;
    pub const kValueUnavailableAccessor: u16 = 1041;
    pub const kWrappedFunctionLengthAccessor: u16 = 1042;
    pub const kWrappedFunctionNameAccessor: u16 = 1043;
    pub const kInstantiateLazyClosureAccessor: u16 = 1044;
    pub const kEmptyScript: u16 = 1045;
    pub const kNoElementsProtector: u16 = 1046;
    pub const kMegaDOMProtector: u16 = 1047;
    pub const kNoProfilingProtector: u16 = 1048;
    pub const kNoUndetectableObjectsProtector: u16 = 1049;
    pub const kIsConcatSpreadableProtector: u16 = 1050;
    pub const kArraySpeciesProtector: u16 = 1051;
    pub const kTypedArraySpeciesProtector: u16 = 1052;
    pub const kNoDateTimeConfigurationChangeProtector: u16 = 1053;
    pub const kPromiseSpeciesProtector: u16 = 1054;
    pub const kRegExpSpeciesProtector: u16 = 1055;
    pub const kStringLengthProtector: u16 = 1056;
    pub const kArrayIteratorProtector: u16 = 1057;
    pub const kArrayBufferDetachingProtector: u16 = 1058;
    pub const kArrayBufferMutableProtector: u16 = 1059;
    pub const kPromiseHookProtector: u16 = 1060;
    pub const kPromiseResolveProtector: u16 = 1061;
    pub const kMapIteratorProtector: u16 = 1062;
    pub const kPromiseThenProtector: u16 = 1063;
    pub const kSetIteratorProtector: u16 = 1064;
    pub const kStringIteratorProtector: u16 = 1065;
    pub const kStringWrapperToPrimitiveProtector: u16 = 1066;
    pub const kNumberStringNotRegexpLikeProtector: u16 = 1067;
    pub const kStringSplitCache: u16 = 1068;
    pub const kRegExpMultipleCache: u16 = 1069;
    pub const kRegExpMatchGlobalAtomCache: u16 = 1070;
    pub const kBuiltinsConstantsTable: u16 = 1071;
    pub const kSourceTextModuleExecuteAsyncModuleFulfilledSFI: u16 = 1072;
    pub const kSourceTextModuleExecuteAsyncModuleRejectedSFI: u16 = 1073;
    pub const kAsyncDisposableStackOnFulfilledSharedFun: u16 = 1074;
    pub const kAsyncDisposableStackOnRejectedSharedFun: u16 = 1075;
    pub const kAsyncDisposeFromSyncDisposeSharedFun: u16 = 1076;
    pub const kProxyRevokeSharedFun: u16 = 1077;
    pub const kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun: u16 = 1078;
    pub const kAsyncFunctionAwaitRejectClosureSharedFun: u16 = 1079;
    pub const kAsyncFunctionAwaitResolveClosureSharedFun: u16 = 1080;
    pub const kAsyncGeneratorAwaitRejectClosureSharedFun: u16 = 1081;
    pub const kAsyncGeneratorAwaitResolveClosureSharedFun: u16 = 1082;
    pub const kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun: u16 = 1083;
    pub const kAsyncGeneratorReturnClosedResolveClosureSharedFun: u16 = 1084;
    pub const kAsyncGeneratorReturnClosedRejectClosureSharedFun: u16 = 1085;
    pub const kAsyncGeneratorReturnResolveClosureSharedFun: u16 = 1086;
    pub const kAsyncIteratorValueUnwrapSharedFun: u16 = 1087;
    pub const kArrayFromAsyncArrayLikeOnFulfilledSharedFun: u16 = 1088;
    pub const kArrayFromAsyncArrayLikeOnRejectedSharedFun: u16 = 1089;
    pub const kArrayFromAsyncIterableOnFulfilledSharedFun: u16 = 1090;
    pub const kArrayFromAsyncIterableOnRejectedSharedFun: u16 = 1091;
    pub const kPromiseCapabilityDefaultResolveSharedFun: u16 = 1092;
    pub const kPromiseCapabilityDefaultRejectSharedFun: u16 = 1093;
    pub const kPromiseGetCapabilitiesExecutorSharedFun: u16 = 1094;
    pub const kPromiseAllSettledResolveElementClosureSharedFun: u16 = 1095;
    pub const kPromiseAllSettledRejectElementClosureSharedFun: u16 = 1096;
    pub const kPromiseAllResolveElementClosureSharedFun: u16 = 1097;
    pub const kPromiseAnyRejectElementClosureSharedFun: u16 = 1098;
    pub const kPromiseThrowerFinallySharedFun: u16 = 1099;
    pub const kPromiseValueThunkFinallySharedFun: u16 = 1100;
    pub const kPromiseThenFinallySharedFun: u16 = 1101;
    pub const kPromiseCatchFinallySharedFun: u16 = 1102;
    pub const kShadowRealmImportValueFulfilledSharedFun: u16 = 1103;
    pub const kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun: u16 = 1104;
    pub const kEmptyTrustedByteArray: u16 = 1105;
    pub const kEmptyTrustedFixedArray: u16 = 1106;
    pub const kEmptyTrustedWeakFixedArray: u16 = 1107;
    pub const kEmptyProtectedFixedArray: u16 = 1108;
    pub const kEmptyProtectedWeakFixedArray: u16 = 1109;
    pub const kEmptyWasmDispatchTable: u16 = 1110;
    pub const kSmiStringCache: u16 = 1111;
    pub const kDoubleStringCache: u16 = 1112;
    pub const kRegExpSplitCache: u16 = 1113;
    pub const kCachedBigIntDivisor: u16 = 1114;
    pub const kNextCachedBigIntDivisor: u16 = 1115;
    pub const kPublicSymbolTable: u16 = 1116;
    pub const kApiSymbolTable: u16 = 1117;
    pub const kApiPrivateSymbolTable: u16 = 1118;
    pub const kScriptList: u16 = 1119;
    pub const kMaterializedObjects: u16 = 1120;
    pub const kDetachedContexts: u16 = 1121;
    pub const kFeedbackVectorsForProfilingTools: u16 = 1122;
    pub const kSerializedObjects: u16 = 1123;
    pub const kSerializedGlobalProxySizes: u16 = 1124;
    pub const kMessageListeners: u16 = 1125;
    pub const kCurrentMicrotask: u16 = 1126;
    pub const kWeakRefsKeepDuringJob: u16 = 1127;
    pub const kFunctionsMarkedForManualOptimization: u16 = 1128;
    pub const kFunctionsMarkedForDisabledEagerInlining: u16 = 1129;
    pub const kBasicBlockProfilingData: u16 = 1130;
    pub const kSharedWasmMemories: u16 = 1131;
    pub const kDebugLocalsBlockListCache: u16 = 1132;
    pub const kJSToWasmWrappers: u16 = 1133;
    pub const kWasmCanonicalRtts: u16 = 1134;
    pub const kWasmSharedCanonicalRtts: u16 = 1135;
    pub const kErrorStackGetterSharedFun: u16 = 1136;
    pub const kErrorStackSetterSharedFun: u16 = 1137;
    pub const kLastScriptId: u16 = 1138;
    pub const kLastDebuggingId: u16 = 1139;
    pub const kLastStackTraceId: u16 = 1140;
    pub const kNextTemplateSerialNumber: u16 = 1141;
    pub const kConstructStubCreateDeoptPCOffset: u16 = 1142;
    pub const kConstructStubInvokeDeoptPCOffset: u16 = 1143;
    pub const kDeoptPCOffsetAfterAdaptShadowStack: u16 = 1144;
    pub const kInterpreterEntryReturnPCOffset: u16 = 1145;
    pub const kRootListLength: u16 = 1146;
    /// Helper aliases for inclusive regions of root indices.
    pub const kFirstRoot: u16 = 0;
    pub const kLastRoot: u16 = kRootListLength.wrapping_sub(1);
    pub const kReadOnlyRootsCount: u16 = 1032;
    pub const kImmortalImmovableRootsCount: u16 = kReadOnlyRootsCount.wrapping_add(79);
    pub const kFirstReadOnlyRoot: u16 = kFirstRoot;
    pub const kLastReadOnlyRoot: u16 = kFirstReadOnlyRoot.wrapping_add(kReadOnlyRootsCount).wrapping_sub(1);
    pub const kFirstHeapNumberRoot: u16 = kNanValue;
    pub const kLastHeapNumberRoot: u16 = kSmiMaxValuePlusOne;
    /// Keep this in sync with the first map allocated by
    /// Heap::CreateLateReadOnlyJSReceiverMaps.
    pub const kFirstJSReceiverMapRoot: u16 = kJSMessageObjectMap;
    pub const kSingleCharacterStringRootsCount: u16 = 256;
    pub const kFirstSingleCharacterString: u16 = kascii_nul_string;
    pub const kLastSingleCharacterString: u16 =
        kFirstSingleCharacterString.wrapping_add(kSingleCharacterStringRootsCount).wrapping_sub(1);
    /// Use for fast protector update checks
    pub const kFirstNameForProtector: u16 = kconstructor_string;
    pub const kNameForProtectorCount: u16 = 12;
    pub const kLastNameForProtector: u16 = kFirstNameForProtector.wrapping_add(kNameForProtectorCount).wrapping_sub(1);
    pub const kTrustedObjectMapRootsCount: u16 = 27;
    pub const kFirstTrustedObjectMap: u16 = kAtomRegExpDataMap;
    pub const kLastTrustedObjectMap: u16 =
        kFirstTrustedObjectMap.wrapping_add(kTrustedObjectMapRootsCount).wrapping_sub(1);
    pub const kSerializableTrustedObjectMapRootsCount: u16 = 7;
    pub const kFirstSerializableTrustedObjectMap: u16 = kBytecodeArrayMap;
    pub const kLastSerializableTrustedObjectMap: u16 =
        kFirstSerializableTrustedObjectMap.wrapping_add(kSerializableTrustedObjectMapRootsCount).wrapping_sub(1);
    /// The strong roots visited by the garbage collector (not including read-only
    /// roots).
    pub const kMutableRootsCount: u16 = 106;
    pub const kFirstStrongRoot: u16 = kLastReadOnlyRoot.wrapping_add(1);
    pub const kLastStrongRoot: u16 = kFirstStrongRoot.wrapping_add(kMutableRootsCount).wrapping_sub(1);
    /// All of the strong roots plus the read-only roots.
    pub const kFirstStrongOrReadOnlyRoot: u16 = kFirstRoot;
    pub const kLastStrongOrReadOnlyRoot: u16 = kLastStrongRoot;
    /// All immortal immovable roots including read only ones.
    pub const kFirstImmortalImmovableRoot: u16 = kFirstReadOnlyRoot;
    pub const kLastImmortalImmovableRoot: u16 =
        kFirstImmortalImmovableRoot.wrapping_add(kImmortalImmovableRootsCount).wrapping_sub(1);
    pub const kFirstSmiRoot: u16 = kLastStrongRoot.wrapping_add(1);
    pub const kLastSmiRoot: u16 = kLastRoot;
    pub const kFirstBuiltinWithSfiRoot: u16 = kProxyRevokeSharedFun;
    pub const kLastBuiltinWithSfiRoot: u16 = kFirstBuiltinWithSfiRoot.wrapping_add(28).wrapping_sub(1);
}

// clang-format on
const _: () = assert!(root_index::kFirstSingleCharacterString == root_index::kascii_nul_string);

const _: () = assert!(root_index::kLastSingleCharacterString == root_index::klatin1_ff_string);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kconstructor_string);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kis_concat_spreadable_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kiterator_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kmatch_all_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::knext_string);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kreplace_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kresolve_string);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kspecies_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::ksplit_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kthen_string);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kto_primitive_symbol);

const _: () = assert!(root_index::kFirstNameForProtector <= root_index::kvalueOf_string);

const _: () = assert!(root_index::kconstructor_string <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kis_concat_spreadable_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kiterator_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kmatch_all_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::knext_string <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kreplace_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kresolve_string <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kspecies_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::ksplit_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kthen_string <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kto_primitive_symbol <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kvalueOf_string <= root_index::kLastNameForProtector);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kAtomRegExpDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kBytecodeArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kCodeMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kDebugInfoMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kAtomRegExpDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kBytecodeArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kCodeMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kDebugInfoMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kInstructionStreamMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kInterpreterDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kIrRegExpDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kProtectedFixedArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kProtectedWeakFixedArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kRegExpDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kSharedFunctionInfoWrapperMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kTrustedByteArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kTrustedFixedArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kTrustedForeignMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kTrustedWeakFixedArrayMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kUncompiledDataWithPreparseDataAndJobMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kUncompiledDataWithPreparseDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kUncompiledDataWithoutPreparseDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kUncompiledDataWithoutPreparseDataWithJobMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmCapiFunctionDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmDispatchTableForImportsMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmDispatchTableMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmExportedFunctionDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmImportDataMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmInternalFunctionMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmSuspenderObjectMap);

const _: () = assert!(root_index::kFirstTrustedObjectMap <= root_index::kWasmTrustedInstanceDataMap);

const _: () = assert!(root_index::kInstructionStreamMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kInterpreterDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kIrRegExpDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kProtectedFixedArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kProtectedWeakFixedArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kRegExpDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kSharedFunctionInfoWrapperMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kTrustedByteArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kTrustedFixedArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kTrustedForeignMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kTrustedWeakFixedArrayMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kUncompiledDataWithPreparseDataAndJobMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kUncompiledDataWithPreparseDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kUncompiledDataWithoutPreparseDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kUncompiledDataWithoutPreparseDataWithJobMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmCapiFunctionDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmDispatchTableForImportsMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmDispatchTableMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmExportedFunctionDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmImportDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmInternalFunctionMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmSuspenderObjectMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kWasmTrustedInstanceDataMap <= root_index::kLastTrustedObjectMap);

const _: () = assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () = assert!(root_index::kBytecodeArrayMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () = assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kBytecodeArrayMap);

const _: () = assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kTrustedByteArrayMap);

const _: () = assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kTrustedFixedArrayMap);

const _: () =
    assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kUncompiledDataWithPreparseDataAndJobMap);

const _: () = assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kUncompiledDataWithPreparseDataMap);

const _: () =
    assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kUncompiledDataWithoutPreparseDataMap);

const _: () =
    assert!(root_index::kFirstSerializableTrustedObjectMap <= root_index::kUncompiledDataWithoutPreparseDataWithJobMap);

const _: () = assert!(root_index::kTrustedByteArrayMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () = assert!(root_index::kTrustedFixedArrayMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () =
    assert!(root_index::kUncompiledDataWithPreparseDataAndJobMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () = assert!(root_index::kUncompiledDataWithPreparseDataMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () =
    assert!(root_index::kUncompiledDataWithoutPreparseDataMap <= root_index::kLastSerializableTrustedObjectMap);

const _: () =
    assert!(root_index::kUncompiledDataWithoutPreparseDataWithJobMap <= root_index::kLastSerializableTrustedObjectMap);

/// Represents a storage of V8 heap roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTable {
    pub roots_: [usize; RootsTable::kEntriesCount],
}

impl RootsTable {
    pub const kEntriesCount: usize = root_index::kRootListLength as usize;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).roots_ = [0; Self::kEntriesCount]; }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, root_index: RootIndex) -> *const usize {
        let index = root_index as usize;
        (&raw const (*this).roots_ as *const usize).add(index)
    }

    #[inline]
    pub unsafe fn slot(this: *mut Self, root_index: RootIndex) -> FullObjectSlot {
        let index = root_index as usize;
        FullObjectSlot::new_usize_ptr((&raw mut (*this).roots_ as *mut usize).add(index))
    }

    #[inline]
    pub unsafe fn name(root_index: RootIndex) -> *const i8 {
        let index = root_index as usize;
        *(RootsTable_root_names_.p() as *mut *const i8).add(index)
    }

    #[inline]
    pub unsafe fn offset_of(root_index: RootIndex) -> i32 { root_index as i32 * kSystemPointerSize }

    /// Immortal immovable root objects are allocated in OLD space and GC never
    /// moves them and the root table entries are guaranteed to not be modified
    /// after initialization. Note, however, that contents of those root objects
    /// that are allocated in writable space can still be modified after
    /// initialization.
    /// Generated code can treat direct references to these roots as constants.
    #[inline]
    pub unsafe fn IsImmortalImmovable(root_index: RootIndex) -> bool {
        const { assert!(root_index::kFirstImmortalImmovableRoot as i32 == 0) };
        root_index <= root_index::kLastImmortalImmovableRoot
    }

    #[inline]
    pub unsafe fn IsReadOnly(root_index: RootIndex) -> bool {
        const { assert!(root_index::kFirstReadOnlyRoot as i32 == 0) };
        root_index <= root_index::kLastReadOnlyRoot
    }

    #[inline]
    pub unsafe fn IsInTrustedObjectMapList(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(root_index::kFirstTrustedObjectMap as u32)
            < root_index::kTrustedObjectMapRootsCount as u32
    }

    #[inline]
    pub unsafe fn IsInSerializableTrustedObjectMapList(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(root_index::kFirstSerializableTrustedObjectMap as u32)
            < root_index::kSerializableTrustedObjectMapRootsCount as u32
    }

    #[inline]
    pub unsafe fn SingleCharacterStringIndex(c: i32) -> RootIndex {
        const { assert!(root_index::kFirstReadOnlyRoot as i32 == 0) };
        root_index::kFirstSingleCharacterString.wrapping_add(c as RootIndex)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[0])
    }

    /// The read-only, strong and Smi roots as defined by these accessors are all
    /// disjoint.
    #[inline]
    pub unsafe fn read_only_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[0])
    }

    #[inline]
    pub unsafe fn strong_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[1032])
    }

    #[inline]
    pub unsafe fn strong_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[1138])
    }

    #[inline]
    pub unsafe fn smi_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).roots_[1138])
    }

    #[inline]
    pub unsafe fn smi_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(
            (&raw const (*this).roots_ as *const usize).add(root_index::kLastSmiRoot as usize + 1),
        )
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, root_index: RootIndex) -> *mut usize {
        let index = root_index as usize;
        (&raw mut (*this).roots_ as *mut usize).add(index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyRoots {
    pub read_only_roots_: *mut usize,
}

impl ReadOnlyRoots {
    pub const kEntriesCount: usize = root_index::kReadOnlyRootsCount as usize;

    #[inline(always)]
    pub unsafe fn new_usize_ptr(ro_roots: *mut usize) -> Self { Self { read_only_roots_: ro_roots } }
}

/// Subclass for RORoots loaded specifically early in the snapshot
/// deserializtion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyReadOnlyRoots {
    pub base: ReadOnlyRoots,
}

impl EarlyReadOnlyRoots {
    #[inline]
    pub unsafe fn new(roots: ReadOnlyRoots) -> Self { Self { base: roots } }
}
