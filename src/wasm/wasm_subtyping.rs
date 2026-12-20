// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-subtyping.cc, src/wasm/wasm-subtyping.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::array::{__Cr_array_b7f31, array_array_StandardType_17_17, array_array_bool_17_17};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::base_op_eq_T_T_b5b25;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalValueType, Exactness, GenericKind, HeapType, IsNullKind, ModuleTypeIndex, Nullability, StandardType,
    ValueType, ValueTypeBase, generic_kind, kAnySubtype, kExact, kNoSuperType, kNonNullable, kNullable, kWasmBottom,
    kWasmTop, ref_type_kind, standard_type,
};
use crate::src::wasm::wasm_module::{GetSubtypingDepth, TypeDefinition, WasmModule};

pub unsafe fn EquivalentIndices(index1: ModuleTypeIndex, index2: ModuleTypeIndex, module: *const WasmModule) -> bool {
    if index1.op_eq(index2) {
        return true;
    }
    if !index1.base.valid() || !index2.base.valid() {
        return false;
    }
    WasmModule::canonical_type_id(module, index1).op_eq(WasmModule::canonical_type_id(module, index2))
}

pub unsafe fn ValidStructSubtypeDefinition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: *const WasmModule,
) -> bool {
    let sub_def = WasmModule::type_(module, subtype_index);
    let super_def = WasmModule::type_(module, supertype_index);
    let sub_struct = *(*sub_def).struct_type();
    let super_struct = *(*super_def).struct_type();
    if StructTypeBase::field_count(sub_struct as *const StructTypeBase)
        < StructTypeBase::field_count(super_struct as *const StructTypeBase)
    {
        return false;
    }
    let mut i: u32 = 0;
    while i < StructTypeBase::field_count(super_struct as *const StructTypeBase) {
        let sub_mut = StructTypeBase::mutability(sub_struct as *const StructTypeBase, i);
        let super_mut = StructTypeBase::mutability(super_struct as *const StructTypeBase, i);
        if sub_mut != super_mut
            || (sub_mut
                && !EquivalentTypes(StructType::field(sub_struct, i), StructType::field(super_struct, i), module))
            || (!sub_mut
                && !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    StructType::field(sub_struct, i),
                    StructType::field(super_struct, i),
                    module,
                ))
        {
            return false;
        }
        i = i.wrapping_add(1);
    }
    if (*sub_def).descriptor.base.valid() {
        // If a type has a descriptor, its supertype must also have a descriptor,
        // and the supertype's descriptor must be a declared supertype of the
        // subtype's descriptor.
        if !(*super_def).descriptor.base.valid() {
            return false;
        }
        if !EquivalentIndices(WasmModule::supertype(module, (*sub_def).descriptor), (*super_def).descriptor, module) {
            return false;
        }
    } else {
        // If a type has no descriptor, its supertype must not have one either.
        if (*super_def).descriptor.base.valid() {
            return false;
        }
    }
    if (*sub_def).describes.base.valid() {
        // If a type is a descriptor, its supertype must also be a descriptor, and
        // must describe a declared supertype of the subtype's described type.
        if !(*super_def).describes.base.valid() {
            return false;
        }
        if !EquivalentIndices(WasmModule::supertype(module, (*sub_def).describes), (*super_def).describes, module) {
            return false;
        }
    } else {
        // A type and its supertype must either both be descriptors, or both not.
        if (*super_def).describes.base.valid() {
            return false;
        }
    }
    true
}

pub unsafe fn ValidArraySubtypeDefinition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: *const WasmModule,
) -> bool {
    let sub_array = *(*WasmModule::type_(module, subtype_index)).array_type();
    let super_array = *(*WasmModule::type_(module, supertype_index)).array_type();
    let sub_mut = (*sub_array).base.mutability();
    let super_mut = (*super_array).base.mutability();
    (sub_mut && super_mut && EquivalentTypes((*sub_array).element_type(), (*super_array).element_type(), module))
        || (!sub_mut
            && !super_mut
            && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                (*sub_array).element_type(),
                (*super_array).element_type(),
                module,
            ))
}

pub unsafe fn ValidFunctionSubtypeDefinition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: *const WasmModule,
) -> bool {
    let sub_func = (*WasmModule::type_(module, subtype_index)).function_sig;
    let super_func = (*WasmModule::type_(module, supertype_index)).function_sig;
    if Signature::<ValueType>::parameter_count(sub_func) != Signature::<ValueType>::parameter_count(super_func)
        || Signature::<ValueType>::return_count(sub_func) != Signature::<ValueType>::return_count(super_func)
    {
        return false;
    }
    let mut i: u32 = 0;
    while (i as usize) < Signature::<ValueType>::parameter_count(sub_func) {
        // Contravariance for params.
        if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
            *Signature::<ValueType>::parameters(super_func).op_index(i as usize),
            *Signature::<ValueType>::parameters(sub_func).op_index(i as usize),
            module,
        ) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    let mut i: u32 = 0;
    while (i as usize) < Signature::<ValueType>::return_count(sub_func) {
        // Covariance for returns.
        if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
            *Signature::<ValueType>::returns(sub_func).op_index(i as usize),
            *Signature::<ValueType>::returns(super_func).op_index(i as usize),
            module,
        ) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn ValidContinuationSubtypeDefinition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: *const WasmModule,
) -> bool {
    let sub_cont = *(*WasmModule::type_(module, subtype_index)).cont_type();
    let super_cont = *(*WasmModule::type_(module, supertype_index)).cont_type();
    IsHeapSubtypeOf(
        WasmModule::heap_type(module, (*sub_cont).contfun_typeindex()),
        WasmModule::heap_type(module, (*super_cont).contfun_typeindex()),
        module,
    )
}

/// For some purposes, we can treat all custom structs like the generic
/// "structref", etc.
pub unsafe fn UpcastToStandardType(type_: ValueTypeBase) -> StandardType {
    if !type_.has_index() {
        return type_.standard_type();
    }
    match type_.ref_type_kind() {
        ref_type_kind::kStruct => return standard_type::kStruct,
        ref_type_kind::kArray => return standard_type::kArray,
        ref_type_kind::kFunction => return standard_type::kFunc,
        ref_type_kind::kCont => return standard_type::kCont,
        ref_type_kind::kOther => {}
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static kValueTypeLookupMap: rt::Const<__Cr_array_b7f31<GenericKind, 31>> =
    rt::Const::new(__Cr_array_b7f31::<GenericKind, 31> {
        __elems_: [
            generic_kind::kVoid,
            generic_kind::kTop,
            generic_kind::kBottom,
            generic_kind::kExternString,
            generic_kind::kNoCont,
            generic_kind::kNoExn,
            generic_kind::kNoExtern,
            generic_kind::kNoFunc,
            generic_kind::kNoWaitqueue,
            generic_kind::kNone,
            generic_kind::kFunc,
            generic_kind::kAny,
            generic_kind::kExtern,
            generic_kind::kExn,
            generic_kind::kCont,
            generic_kind::kWaitqueue,
            generic_kind::kEq,
            generic_kind::kStruct,
            generic_kind::kArray,
            generic_kind::kString,
            generic_kind::kStringViewWtf8,
            generic_kind::kStringViewWtf16,
            generic_kind::kStringViewIter,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
            generic_kind::kVoid,
        ],
    });

#[inline]
pub unsafe fn ToGenericKind(type_: StandardType) -> GenericKind {
    *__Cr_array_b7f31::<GenericKind, 31>::op_index_const(kValueTypeLookupMap.p(), type_ as usize)
}

pub const kNotRelatedSentinel: u8 = 0xFF;

pub static kCondensedIndexLookupMap: rt::Const<__Cr_array_b7f31<u8, 31>> = rt::Const::new(__Cr_array_b7f31::<u8, 31> {
    __elems_: [
        255, 255, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255,
    ],
});

#[inline]
pub unsafe fn CondensedIndex(type_: StandardType) -> u8 {
    *__Cr_array_b7f31::<u8, 31>::op_index_const(kCondensedIndexLookupMap.p(), type_ as usize)
}

/// A 2D map (type, type) -> bool indicating transitive subtype relationships.
/// Keyed by "condensed" indices to save space.
pub static kSubtypeLookupMap2: rt::Const<array_array_bool_17_17> = rt::Const::new(array_array_bool_17_17 {
    __elems_: [
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                true, false, false, false, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, true, false, false, false, false, false, false, false, false, false, true, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, true, false, false, false, false, false, false, false, true, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                true, false, false, true, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, true, false, false, true, false, false, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, true, false, false, false, false, false, false, true, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, true, false, true, false, false, false, false, true, true,
                true, true,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, true, false, false, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, false, false, true, false, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, false, false, false, true, false, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, false, false, false, false, true, false, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, false,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, true,
                false, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, false,
                true, false,
            ],
        },
        __Cr_array_b7f31::<bool, 17> {
            __elems_: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, false, false,
                false, true,
            ],
        },
    ],
});

/// The "public" accessor for looking up subtyping of standard types.
#[inline]
pub unsafe fn SubtypeLookup(sub: StandardType, super_: StandardType) -> bool {
    // Note: this implementation strikes a compromise between time and space.
    // We could put everything into the lookup map, but that would significantly
    // increase its size (at the time of this writing: by about 4x), with
    // mostly-sparse additional entries.
    if sub == standard_type::kBottom {
        return true;
    }
    if super_ == standard_type::kTop {
        return true;
    }
    let sub_condensed = CondensedIndex(sub);
    if sub_condensed == kNotRelatedSentinel {
        return sub == super_;
    }
    let super_condensed = CondensedIndex(super_);
    if super_condensed == kNotRelatedSentinel {
        return false;
    }
    *__Cr_array_b7f31::<bool, 17>::op_index_const(
        array_array_bool_17_17::op_index_const(kSubtypeLookupMap2.p(), sub_condensed as usize),
        super_condensed as usize,
    )
}

/// A 2D map (type, type) -> type caching the lowest common supertype.
/// Keyed by "condensed" indices to save space.
pub static kCommonAncestorLookupMap: rt::Const<array_array_StandardType_17_17> =
    rt::Const::new(array_array_StandardType_17_17 {
        __elems_: [
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kExternString,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExternString,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kNoCont,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kCont,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kNoExn,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExn,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kExternString,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kNoExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kNoFunc,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kFunc,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kNoWaitqueue,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kWaitqueue,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    9,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kEq,
                    standard_type::kStruct,
                    standard_type::kArray,
                    standard_type::kString,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kFunc,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kFunc,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kAny,
                    standard_type::kAny,
                    standard_type::kAny,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExtern,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExn,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kExn,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kCont,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kCont,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kWaitqueue,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kWaitqueue,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kEq,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kEq,
                    standard_type::kEq,
                    standard_type::kEq,
                    standard_type::kAny,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kStruct,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kEq,
                    standard_type::kStruct,
                    standard_type::kEq,
                    standard_type::kAny,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kArray,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kEq,
                    standard_type::kEq,
                    standard_type::kArray,
                    standard_type::kAny,
                ],
            },
            __Cr_array_b7f31::<StandardType, 17> {
                __elems_: [
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kString,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kTop,
                    standard_type::kAny,
                    standard_type::kAny,
                    standard_type::kAny,
                    standard_type::kString,
                ],
            },
        ],
    });

/// The "public" accessor for looking up common supertypes of standard types.
#[inline]
pub unsafe fn CommonAncestorLookup(t1: StandardType, t2: StandardType) -> StandardType {
    if t1 == standard_type::kBottom {
        return t2;
    }
    if t2 == standard_type::kBottom {
        return t1;
    }
    if t1 == standard_type::kTop {
        return t1;
    }
    if t2 == standard_type::kTop {
        return t2;
    }
    let t1_condensed = CondensedIndex(t1);
    if t1_condensed == kNotRelatedSentinel {
        return if t2 == t1 { t1 } else { standard_type::kTop };
    }
    let t2_condensed = CondensedIndex(t2);
    if t2_condensed == kNotRelatedSentinel {
        return standard_type::kTop;
    }
    *__Cr_array_b7f31::<StandardType, 17>::op_index_const(
        array_array_StandardType_17_17::op_index_const(kCommonAncestorLookupMap.p(), t1_condensed as usize),
        t2_condensed as usize,
    )
}

//
// Null-related things.

pub unsafe fn NullSentinelImpl(type_: HeapType) -> HeapType {
    let standard = UpcastToStandardType(type_.base);
    for candidate in rt::values_in(NullSentinelImpl_candidates.p()) {
        if SubtypeLookup(candidate, standard) {
            return HeapType::Generic(ToGenericKind(candidate), type_.base.is_shared());
        }
    }
    if type_.base.is_string_view() {
        // TODO(12868): This special case reflects unresolved discussion. If string
        // views aren't nullable, they shouldn't really show up here at all.
        return type_;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static NullSentinelImpl_candidates: rt::Const<[StandardType; 6]> = rt::Const::new([
    standard_type::kNoCont,
    standard_type::kNoExn,
    standard_type::kNoExtern,
    standard_type::kNoFunc,
    standard_type::kNoWaitqueue,
    standard_type::kNone,
]);

pub unsafe fn IsGenericSubtypeOfIndexedTypes(type_: ValueTypeBase) -> bool {
    let kind = ToGenericKind(type_.standard_type());
    IsNullKind(kind) || kind == generic_kind::kBottom
}

pub unsafe fn ValidSubtypeDefinition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: *const WasmModule,
) -> bool {
    let subtype = WasmModule::type_(module, subtype_index);
    let supertype = WasmModule::type_(module, supertype_index);
    if (*subtype).kind != (*supertype).kind {
        return false;
    }
    if (*supertype).is_final {
        return false;
    }
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>((*subtype).is_shared, (*supertype).is_shared) {
        return false;
    }
    match (*subtype).kind {
        TypeDefinition::kFunction => return ValidFunctionSubtypeDefinition(subtype_index, supertype_index, module),
        TypeDefinition::kStruct => return ValidStructSubtypeDefinition(subtype_index, supertype_index, module),
        TypeDefinition::kArray => return ValidArraySubtypeDefinition(subtype_index, supertype_index, module),
        TypeDefinition::kCont => return ValidContinuationSubtypeDefinition(subtype_index, supertype_index, module),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Common parts of the implementation for ValueType and CanonicalValueType.
pub unsafe fn IsSubtypeOf_CommonImpl(subtype: ValueTypeBase, supertype: ValueTypeBase) -> __Cr_optional_15d95<bool> {
    if subtype.is_bottom() {
        return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
    }
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>(subtype.is_shared(), supertype.is_shared()) {
        return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
    }
    if subtype.can_be_i31() && !supertype.can_be_i31() {
        return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
    }
    if supertype.has_index() {
        if subtype.has_index() {
            // Only exact types can possibly be subtypes of other exact types.
            if supertype.is_exact() && !subtype.is_exact() {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
            }
            // If both types are indexed, the specialized implementations need to
            // take care of it.
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        }
        // Subtype is generic. It can only be a subtype if it is a none-type.
        if !IsGenericSubtypeOfIndexedTypes(subtype) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        }
    }
    __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(SubtypeLookup(
        UpcastToStandardType(subtype),
        UpcastToStandardType(supertype),
    ))
}

#[inline(never)]
pub unsafe fn IsSubtypeOfImpl_HeapType(
    subtype: HeapType,
    supertype: HeapType,
    sub_module: *const WasmModule,
    super_module: *const WasmModule,
) -> bool {
    let mut result = IsSubtypeOf_CommonImpl(subtype.base, supertype.base);
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut result);
    }
    let mut sub_index = subtype.ref_index();
    let super_canon = WasmModule::canonical_type_id(super_module, supertype.ref_index());
    // Comparing canonicalized type indices handles both different modules
    // and different recgroups in the same module.
    if supertype.base.is_exact() {
        return WasmModule::canonical_type_id(sub_module, sub_index).op_eq(super_canon);
    }
    loop {
        if WasmModule::canonical_type_id(sub_module, sub_index).op_eq(super_canon) {
            return true;
        }
        sub_index = WasmModule::supertype(sub_module, sub_index);
        if !sub_index.base.valid() {
            break;
        }
    }
    false
}

#[inline(never)]
pub unsafe fn IsSubtypeOfImpl_ValueType(
    subtype: ValueType,
    supertype: ValueType,
    sub_module: *const WasmModule,
    super_module: *const WasmModule,
) -> bool {
    // Note: it seems tempting to handle <top> and the numeric types
    // with the lookup-based mechanism we'll ultimately call. But that would
    // require guarding the checks for nullability and sharedness behind
    // checks for being reftypes, so it would end up being more complicated,
    // not less.
    if supertype.base.is_top() {
        return true;
    }
    if subtype.base.is_numeric() {
        return subtype.op_eq(supertype);
    }
    if supertype.base.is_numeric() {
        return subtype.base.is_bottom();
    }
    if subtype.base.is_nullable() && !supertype.base.is_nullable() {
        return false;
    }
    let sub_heap = subtype.heap_type();
    let super_heap = supertype.heap_type();
    if sub_heap.op_eq(super_heap) && sub_module == super_module {
        return true;
    }
    IsSubtypeOfImpl_HeapType(sub_heap, super_heap, sub_module, super_module)
}

#[inline(never)]
pub unsafe fn IsSubtypeOfImpl(subtype: CanonicalValueType, supertype: CanonicalValueType) -> bool {
    if supertype.base.is_top() {
        return true;
    }
    if subtype.base.is_numeric() {
        return false;
    }
    if supertype.base.is_numeric() {
        return subtype.base.is_bottom();
    }
    if subtype.base.is_nullable() && !supertype.base.is_nullable() {
        return false;
    }
    let mut result = IsSubtypeOf_CommonImpl(subtype.base, supertype.base);
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut result);
    }
    let sub_index = subtype.ref_index();
    let super_index = supertype.ref_index();
    // Can happen despite subtype != supertype, e.g. when nullability differs.
    if sub_index.op_eq(super_index) {
        return true;
    }
    if supertype.base.is_exact() {
        return false;
    }
    TypeCanonicalizer::IsHeapSubtype(GetTypeCanonicalizer(), sub_index, super_index)
}

/// Checks if type1, defined in module1, is equivalent with type2, defined in
/// module2.
/// Type equivalence (~) is described by the following rules:
/// - Two numeric or generic types are equivalent iff they are equal.
/// - Two indexed heap types are equivalent iff they are iso-recursively
///   equivalent (aka their canonicalized indices are equal).
#[inline(never)]
pub unsafe fn EquivalentTypes(type1: ValueType, type2: ValueType, module: *const WasmModule) -> bool {
    if type1.op_eq(type2) {
        return true;
    }
    if !type1.base.has_index() || !type2.base.has_index() {
        return type1.op_eq(type2);
    }
    if type1.base.nullability() != type2.base.nullability() {
        return false;
    }
    if type1.base.can_be_i31() != type2.base.can_be_i31() {
        return false;
    }
    if type1.base.is_exact() != type2.base.is_exact() {
        return false;
    }
    EquivalentIndices(type1.ref_index(), type2.ref_index(), module)
}

#[inline(never)]
pub unsafe fn EquivalentTypes_WasmModule_ptr(
    type1: ValueType,
    type2: ValueType,
    module1: *const WasmModule,
    module2: *const WasmModule,
) -> bool {
    if type1.op_eq(type2) && module1 == module2 {
        return true;
    }
    if !type1.base.has_index() || !type2.base.has_index() {
        return type1.op_eq(type2);
    }
    if type1.base.nullability() != type2.base.nullability() {
        return false;
    }
    if type1.base.can_be_i31() != type2.base.can_be_i31() {
        return false;
    }
    if type1.base.is_exact() != type2.base.is_exact() {
        return false;
    }
    WasmModule::canonical_type_id(module1, type1.ref_index())
        .op_eq(WasmModule::canonical_type_id(module2, type2.ref_index()))
}

/// Returns the least common ancestor of two type indices, as a type index in
/// {module1}.
pub unsafe fn CommonAncestor(type1: HeapType, type2: HeapType, module: *const WasmModule) -> HeapType {
    let both_shared = type1.base.is_shared();
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>(both_shared, type2.base.is_shared()) {
        return HeapType { base: kWasmTop.base.base };
    }
    let mut type_index1 = type1.ref_index();
    let mut type_index2 = type2.ref_index();
    let mut depth1 = GetSubtypingDepth(module, type_index1);
    let mut depth2 = GetSubtypingDepth(module, type_index2);
    while depth1 > depth2 {
        type_index1 = WasmModule::supertype(module, type_index1);
        depth1 = depth1.wrapping_sub(1);
    }
    while depth2 > depth1 {
        type_index2 = WasmModule::supertype(module, type_index2);
        depth2 = depth2.wrapping_sub(1);
    }
    while !type_index1.op_eq(kNoSuperType) && !EquivalentIndices(type_index1, type_index2, module) {
        type_index1 = WasmModule::supertype(module, type_index1);
        type_index2 = WasmModule::supertype(module, type_index2);
    }
    let kind1 = type1.base.ref_type_kind();
    if !type_index1.op_eq(kNoSuperType) {
        return HeapType::Index(type_index1, both_shared, kind1, kAnySubtype);
    }
    // No indexed type was found as common ancestor, so we can treat both types
    // as generic.
    let generic_ancestor = CommonAncestorLookup(UpcastToStandardType(type1.base), UpcastToStandardType(type2.base));
    HeapType::Generic(ToGenericKind(generic_ancestor), both_shared)
}

/// Returns the least common ancestor of an abstract heap type {type1}, and
/// another heap type {type2}.
pub unsafe fn CommonAncestorWithAbstract(heap1: HeapType, heap2: HeapType) -> HeapType {
    let is_shared = heap1.base.is_shared();
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>(is_shared, heap2.base.is_shared()) {
        return HeapType { base: kWasmTop.base.base };
    }
    // If {heap2} is an indexed type, then {heap1} could be a subtype of it if
    // it is a none-type. In that case, {heap2} is the common ancestor.
    let mut is_sub = IsSubtypeOf_CommonImpl(heap1.base, heap2.base);
    if *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut is_sub) {
        return heap2;
    }
    // Otherwise, we can treat {heap2} like its generic supertype (e.g. any
    // indexed struct is "rounded up" to structref).
    let generic_ancestor = CommonAncestorLookup(UpcastToStandardType(heap1.base), UpcastToStandardType(heap2.base));
    HeapType::Generic(ToGenericKind(generic_ancestor), is_shared)
}

pub unsafe fn UnionExactness(type1: HeapType, type2: HeapType, module: *const WasmModule) -> Exactness {
    // The union of two types could be exact in these cases:
    // - if both types are exact and the same type index
    // - if one type is an exact indexed type, and the other is the matching
    //   none-type.
    if type1.base.is_exact() {
        if type2.base.is_exact() {
            let same = EquivalentIndices(type1.ref_index(), type2.ref_index(), module);
            return if same { kExact } else { kAnySubtype };
        }
        // Possibly compatible, actual subtyping check will follow.
        if type2.base.is_none_type() {
            return kExact;
        }
    } else if type2.base.is_exact() {
        if type1.base.is_none_type() {
            return kExact;
        }
    }
    kAnySubtype
}

pub unsafe fn Union(type1: ValueType, type2: ValueType, module: *const WasmModule) -> TypeInModule {
    if kWasmTop.base.op_eq(type1) || kWasmTop.base.op_eq(type2) {
        return TypeInModule::new_ValueType(kWasmTop.base.to_ValueType(), module);
    }
    if kWasmBottom.base.op_eq(type1) {
        return TypeInModule::new_ValueType(type2, module);
    }
    if kWasmBottom.base.op_eq(type2) {
        return TypeInModule::new_ValueType(type1, module);
    }
    if !type1.base.is_ref() || !type2.base.is_ref() {
        return TypeInModule::new_ValueType(
            if type1.op_eq(type2) { type1 } else { kWasmTop.base.to_ValueType() },
            module,
        );
    }
    let nullability: Nullability =
        if type1.base.is_nullable() || type2.base.is_nullable() { kNullable } else { kNonNullable };
    let can_be_i31 = type1.base.can_be_i31() || type2.base.can_be_i31();
    let heap1 = type1.heap_type().AsNonI31();
    let heap2 = type2.heap_type().AsNonI31();
    let exactness = UnionExactness(heap1, heap2, module);
    if heap1.op_eq(heap2) {
        return TypeInModule::new_ValueType(
            type1.AsNullable(nullability).AsCanBeI31(can_be_i31).AsExactIfIndexed(exactness),
            module,
        );
    }
    let result_type: HeapType = if heap1.base.is_abstract_ref() {
        CommonAncestorWithAbstract(heap1, heap2)
    } else if heap2.base.is_abstract_ref() {
        CommonAncestorWithAbstract(heap2, heap1)
    } else {
        CommonAncestor(heap1, heap2, module)
    };
    // The type could only be kBottom if the input was kBottom but any kBottom
    // HeapType should be "normalized" to kWasmBottom ValueType.
    if result_type.base.is_top() {
        return TypeInModule::new_ValueType(kWasmTop.base.to_ValueType(), module);
    }
    TypeInModule::new_ValueType(
        ValueType::RefMaybeNull(result_type, nullability).AsCanBeI31(can_be_i31).AsExact(exactness),
        module,
    )
}

pub unsafe fn Intersection(type1: ValueType, type2: ValueType, module: *const WasmModule) -> TypeInModule {
    if kWasmTop.base.op_eq(type1) {
        return TypeInModule::new_ValueType(type2, module);
    }
    if kWasmTop.base.op_eq(type2) {
        return TypeInModule::new_ValueType(type1, module);
    }
    if !type1.base.is_ref() || !type2.base.is_ref() {
        return TypeInModule::new_ValueType(
            if type1.op_eq(type2) { type1 } else { kWasmBottom.base.to_ValueType() },
            module,
        );
    }
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>(type1.base.is_shared(), type2.base.is_shared()) {
        return TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), module);
    }
    let nullability: Nullability =
        if type1.base.is_nullable() && type2.base.is_nullable() { kNullable } else { kNonNullable };
    let can_be_i31 = type1.base.can_be_i31() && type2.base.can_be_i31();
    let heap1 = type1.heap_type().AsNonI31();
    let heap2 = type2.heap_type().AsNonI31();
    // A none-type without null and without i31 is uninhabited.
    if nullability == kNonNullable && !can_be_i31 && (heap1.base.is_none_type() || heap2.base.is_none_type()) {
        return TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), module);
    }
    if IsHeapSubtypeOf(heap1, heap2, module) {
        return TypeInModule::new_ValueType(type1.AsNullable(nullability).AsCanBeI31(can_be_i31), module);
    }
    if IsHeapSubtypeOf(heap2, heap1, module) {
        return TypeInModule::new_ValueType(type2.AsNullable(nullability).AsCanBeI31(can_be_i31), module);
    }
    if nullability == kNonNullable && !can_be_i31 {
        return TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), module);
    }
    // Check for common null/none representation.
    let null_type1 = ToNullSentinel(TypeInModule::new_ValueType(type1, module));
    if null_type1.op_eq(ToNullSentinel(TypeInModule::new_ValueType(type2, module))) {
        return TypeInModule::new_ValueType(null_type1.AsNullable(nullability).AsCanBeI31(can_be_i31), module);
    }
    TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), module)
}

/// Returns the matching abstract null type (none, nofunc, noextern, ...).
pub unsafe fn ToNullSentinel(type_: TypeInModule) -> ValueType {
    let null_heap = NullSentinelImpl(type_.type_.heap_type());
    ValueType::RefNull(null_heap)
}

/// Returns the matching top type (any, func, extern, ...).
pub unsafe fn ToTopType(type_: ValueType) -> ValueType {
    let standard = UpcastToStandardType(type_.base);
    for candidate in rt::values_in(ToTopType_candidates.p()) {
        if SubtypeLookup(standard, candidate) {
            return ValueType::Generic(ToGenericKind(candidate), kNullable, type_.base.is_shared());
        }
    }
    if type_.base.is_string_view() {
        // TODO(12868): Unresolved discussion.
        return kWasmTop.base.to_ValueType();
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static ToTopType_candidates: rt::Const<[StandardType; 6]> = rt::Const::new([
    standard_type::kFunc,
    standard_type::kAny,
    standard_type::kExtern,
    standard_type::kExn,
    standard_type::kCont,
    standard_type::kWaitqueue,
]);

pub unsafe fn IsSameTypeHierarchy(type1: HeapType, type2: HeapType) -> bool {
    NullSentinelImpl(type1).op_eq(NullSentinelImpl(type2))
}

/// Checks if {subtype}, defined in {module1}, is a subtype of {supertype},
/// defined in {module2}.
/// Subtyping between value types is described by the following rules
/// (structural subtyping):
/// - numeric types are subtype-related iff they are equal.
/// - (ref null ht1) <: (ref null ht2) iff ht1 <: ht2.
/// - (ref ht1) <: (ref null? ht2) iff ht1 <: ht2.
/// - rtt1 <: rtt2 iff rtt1 ~ rtt2.
/// For heap types, the following subtyping rules hold:
/// - The abstract heap types form the following type hierarchies:
///
///                   any               func         extern      waitqueue
///               /        \             |             |             |
///             eq          \          nofunc       noextern    nowaitqueue
///          /   |   \       \
///       i31  array  struct  string
///          \___|______|_____/
///                  |
///                 none
///
/// - All functions are subtypes of func.
/// - All structs are subtypes of struct.
/// - All arrays are subtypes of array.
/// - An indexed heap type h1 is a subtype of indexed heap type h2 if h2 is
///   transitively an explicit canonical supertype of h1.
/// Note that {any} includes references introduced by the host which belong to
/// none of any's subtypes (e.g. JS objects).
#[inline(always)]
pub unsafe fn IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
    subtype: ValueType,
    supertype: ValueType,
    sub_module: *const WasmModule,
    super_module: *const WasmModule,
) -> bool {
    if subtype.op_eq(supertype) && sub_module == super_module {
        return true;
    }
    IsSubtypeOfImpl_ValueType(subtype, supertype, sub_module, super_module)
}

/// Checks if {subtype} is a subtype of {supertype} (both defined in {module}).
/// TODO(369369573): Make sure this overload is not misused.
#[inline(always)]
pub unsafe fn IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
    subtype: ValueType,
    supertype: ValueType,
    module: *const WasmModule,
) -> bool {
    // If the types are trivially identical, exit early.
    if subtype.op_eq(supertype) {
        return true;
    }
    IsSubtypeOfImpl_ValueType(subtype, supertype, module, module)
}

#[inline(always)]
pub unsafe fn IsSubtypeOf(subtype: CanonicalValueType, supertype: CanonicalValueType) -> bool {
    if subtype.op_eq(supertype) {
        return true;
    }
    IsSubtypeOfImpl(subtype, supertype)
}

/// Checks if {subtype} is a subtype of {supertype} (both defined in {module}).
#[inline(always)]
pub unsafe fn IsHeapSubtypeOf(subtype: HeapType, supertype: HeapType, module: *const WasmModule) -> bool {
    // If the types are trivially identical, exit early.
    if subtype.op_eq(supertype) {
        return true;
    }
    IsSubtypeOfImpl_HeapType(subtype, supertype, module, module)
}

#[inline(always)]
pub unsafe fn HeapTypesUnrelated(heap1: HeapType, heap2: HeapType, module: *const WasmModule) -> bool {
    if heap1.base.is_bottom() || heap2.base.is_bottom() {
        return true;
    }
    if heap1.base.is_top() || heap2.base.is_top() {
        return false;
    }
    if !base_op_eq_T_T_b5b25::<SharedFlagTag>(heap1.base.is_shared(), heap2.base.is_shared()) {
        return true;
    }
    if heap1.base.can_be_i31() && heap2.base.can_be_i31() {
        return false;
    }
    let h1 = heap1.AsNonI31();
    let h2 = heap2.AsNonI31();
    if h1.base.is_none_type() || h2.base.is_none_type() {
        return true;
    }
    !IsHeapSubtypeOf(h1, h2, module) && !IsHeapSubtypeOf(h2, h1, module)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInModule {
    pub type_: ValueType,
    pub module: *const WasmModule,
}

impl TypeInModule {
    #[inline]
    pub unsafe fn new_ValueType(type_: ValueType, module: *const WasmModule) -> Self { Self { type_, module } }

    #[inline]
    pub unsafe fn new() -> Self { Self::new_ValueType(kWasmBottom.base.to_ValueType(), std::ptr::null::<WasmModule>()) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.type_.op_eq(other.type_) && self.module == other.module }
}
