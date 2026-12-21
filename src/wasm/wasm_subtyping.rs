// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-subtyping.cc, src/wasm/wasm-subtyping.h

use crate::lib::array::array;
use crate::lib::optional::optional_2;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::eq;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::value_type::{
    CanonicalValueType, Exactness, GenericKind, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, Nullability, RefTypeKind,
    StandardType, ValueType, ValueTypeBase, WASM_BOTTOM, WASM_TOP, generic_kind, is_null_kind,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule, get_subtyping_depth};
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn is_subtype_of_value_type_with_super_module(
    subtype: ValueType,
    supertype: ValueType,
    sub_module: Ptr<WasmModule>,
    super_module: Ptr<WasmModule>,
) -> bool {
    if subtype.eq(supertype) && sub_module == super_module {
        return true;
    }
    is_subtype_of_impl_value_type(subtype, supertype, sub_module, super_module)
}

/// Checks if {subtype} is a subtype of {supertype} (both defined in {module}).
/// TODO(369369573): Make sure this overload is not misused.
#[inline(always)]
pub unsafe fn is_subtype_of_value_type(subtype: ValueType, supertype: ValueType, module: Ptr<WasmModule>) -> bool {
    // If the types are trivially identical, exit early.
    if subtype.eq(supertype) {
        return true;
    }
    is_subtype_of_impl_value_type(subtype, supertype, module, module)
}

#[inline(always)]
pub unsafe fn is_subtype_of(subtype: CanonicalValueType, supertype: CanonicalValueType) -> bool {
    if subtype.eq(supertype) {
        return true;
    }
    is_subtype_of_impl(subtype, supertype)
}

/// Checks if {subtype} is a subtype of {supertype} (both defined in {module}).
#[inline(always)]
pub unsafe fn is_heap_subtype_of(subtype: HeapType, supertype: HeapType, module: Ptr<WasmModule>) -> bool {
    // If the types are trivially identical, exit early.
    if subtype.eq(supertype) {
        return true;
    }
    is_subtype_of_impl_heap_type(subtype, supertype, module, module)
}

#[inline(always)]
pub unsafe fn heap_types_unrelated(heap1: HeapType, heap2: HeapType, module: Ptr<WasmModule>) -> bool {
    if heap1.is_bottom() || heap2.is_bottom() {
        return true;
    }
    if heap1.is_top() || heap2.is_top() {
        return false;
    }
    if !eq(heap1.is_shared(), heap2.is_shared()) {
        return true;
    }
    if heap1.can_be_i31() && heap2.can_be_i31() {
        return false;
    }
    let h1 = heap1.as_non_i31();
    let h2 = heap2.as_non_i31();
    if h1.is_none_type() || h2.is_none_type() {
        return true;
    }
    !is_heap_subtype_of(h1, h2, module) && !is_heap_subtype_of(h2, h1, module)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInModule {
    pub type_: ValueType,
    pub module: Ptr<WasmModule>,
}

impl TypeInModule {
    #[inline]
    pub unsafe fn with_type(type_: ValueType, module: Ptr<WasmModule>) -> Self { Self { type_, module } }

    #[inline]
    pub unsafe fn new() -> Self { Self::with_type(WASM_BOTTOM.to_value_type(), Ptr::null()) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.type_.eq(other.type_) && self.module == other.module }
}

pub unsafe fn equivalent_indices(index1: ModuleTypeIndex, index2: ModuleTypeIndex, module: Ptr<WasmModule>) -> bool {
    if index1.eq(index2) {
        return true;
    }
    if !index1.valid() || !index2.valid() {
        return false;
    }
    module.canonical_type_id(index1).eq(module.canonical_type_id(index2))
}

pub unsafe fn valid_struct_subtype_definition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: Ptr<WasmModule>,
) -> bool {
    let sub_def = module.type_(subtype_index);
    let super_def = module.type_(supertype_index);
    let sub_struct = *sub_def.struct_type();
    let super_struct = *super_def.struct_type();
    if sub_struct.field_count() < super_struct.field_count() {
        return false;
    }
    let mut i: u32 = 0;
    while i < super_struct.field_count() {
        let sub_mut = sub_struct.mutability(i);
        let super_mut = super_struct.mutability(i);
        if sub_mut != super_mut
            || (sub_mut && !equivalent_types(sub_struct.field(i), super_struct.field(i), module))
            || (!sub_mut && !is_subtype_of_value_type(sub_struct.field(i), super_struct.field(i), module))
        {
            return false;
        }
        i += 1;
    }
    if sub_def.descriptor.valid() {
        // If a type has a descriptor, its supertype must also have a descriptor,
        // and the supertype's descriptor must be a declared supertype of the
        // subtype's descriptor.
        if !super_def.descriptor.valid() {
            return false;
        }
        if !equivalent_indices(module.supertype(sub_def.descriptor), super_def.descriptor, module) {
            return false;
        }
    } else {
        // If a type has no descriptor, its supertype must not have one either.
        if super_def.descriptor.valid() {
            return false;
        }
    }
    if sub_def.describes.valid() {
        // If a type is a descriptor, its supertype must also be a descriptor, and
        // must describe a declared supertype of the subtype's described type.
        if !super_def.describes.valid() {
            return false;
        }
        if !equivalent_indices(module.supertype(sub_def.describes), super_def.describes, module) {
            return false;
        }
    } else {
        // A type and its supertype must either both be descriptors, or both not.
        if super_def.describes.valid() {
            return false;
        }
    }
    true
}

pub unsafe fn valid_array_subtype_definition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: Ptr<WasmModule>,
) -> bool {
    let sub_array = *module.type_(subtype_index).array_type();
    let super_array = *module.type_(supertype_index).array_type();
    let sub_mut = sub_array.mutability();
    let super_mut = super_array.mutability();
    (sub_mut && super_mut && equivalent_types(sub_array.element_type(), super_array.element_type(), module))
        || (!sub_mut
            && !super_mut
            && is_subtype_of_value_type(sub_array.element_type(), super_array.element_type(), module))
}

pub unsafe fn valid_function_subtype_definition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: Ptr<WasmModule>,
) -> bool {
    let sub_func = module.type_(subtype_index).function_sig;
    let super_func = module.type_(supertype_index).function_sig;
    if sub_func.parameter_count() != super_func.parameter_count()
        || sub_func.return_count() != super_func.return_count()
    {
        return false;
    }
    let mut i: u32 = 0;
    while (i as usize) < sub_func.parameter_count() {
        // Contravariance for params.
        if !is_subtype_of_value_type(
            *super_func.parameters().index(i as usize),
            *sub_func.parameters().index(i as usize),
            module,
        ) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    let mut i: u32 = 0;
    while (i as usize) < sub_func.return_count() {
        // Covariance for returns.
        if !is_subtype_of_value_type(
            *sub_func.returns().index(i as usize),
            *super_func.returns().index(i as usize),
            module,
        ) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn valid_continuation_subtype_definition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: Ptr<WasmModule>,
) -> bool {
    let sub_cont = *module.type_(subtype_index).cont_type();
    let super_cont = *module.type_(supertype_index).cont_type();
    is_heap_subtype_of(
        module.heap_type(sub_cont.contfun_typeindex()),
        module.heap_type(super_cont.contfun_typeindex()),
        module,
    )
}

/// For some purposes, we can treat all custom structs like the generic
/// "structref", etc.
pub unsafe fn upcast_to_standard_type(type_: ValueTypeBase) -> StandardType {
    if !type_.has_index() {
        return type_.standard_type();
    }
    match type_.ref_type_kind() {
        RefTypeKind::Struct => return StandardType::Struct,
        RefTypeKind::Array => return StandardType::Array,
        RefTypeKind::Function => return StandardType::Func,
        RefTypeKind::Cont => return StandardType::Cont,
        RefTypeKind::Other => {}
    }
    unreachable!()
}

pub static VALUE_TYPE_LOOKUP_MAP: rt::Const<array<GenericKind, 31>> = rt::Const::new(array::<GenericKind, 31> {
    __elems: [
        generic_kind::VOID,
        generic_kind::TOP,
        generic_kind::BOTTOM,
        generic_kind::EXTERN_STRING,
        generic_kind::NO_CONT,
        generic_kind::NO_EXN,
        generic_kind::NO_EXTERN,
        generic_kind::NO_FUNC,
        generic_kind::NO_WAITQUEUE,
        generic_kind::NONE,
        generic_kind::FUNC,
        generic_kind::ANY,
        generic_kind::EXTERN,
        generic_kind::EXN,
        generic_kind::CONT,
        generic_kind::WAITQUEUE,
        generic_kind::EQ,
        generic_kind::STRUCT,
        generic_kind::ARRAY,
        generic_kind::STRING,
        generic_kind::STRING_VIEW_WTF8,
        generic_kind::STRING_VIEW_WTF16,
        generic_kind::STRING_VIEW_ITER,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
        generic_kind::VOID,
    ],
});

#[inline]
// DCHECK_LT(static_cast<int>(type), static_cast<int>(StandardType::kI32));
pub unsafe fn to_generic_kind(type_: StandardType) -> GenericKind { *VALUE_TYPE_LOOKUP_MAP.p().index(type_ as usize) }

pub const NOT_RELATED_SENTINEL: u8 = 0xFF;

pub static CONDENSED_INDEX_LOOKUP_MAP: rt::Const<array<u8, 31>> = rt::Const::new(array::<u8, 31> {
    __elems: [
        255, 255, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255,
    ],
});

#[inline]
pub unsafe fn condensed_index(type_: StandardType) -> u8 { *CONDENSED_INDEX_LOOKUP_MAP.p().index(type_ as usize) }

/// A 2D map (type, type) -> bool indicating transitive subtype relationships.
/// Keyed by "condensed" indices to save space.
pub static SUBTYPE_LOOKUP_MAP2: rt::Const<array<array<bool, 17>, 17>> = rt::Const::new(array::<array<bool, 17>, 17> {
    __elems: [
        array::<bool, 17> {
            __elems: [
                true, false, false, false, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, true, false, false, false, false, false, false, false, false, false, true, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, true, false, false, false, false, false, false, false, true, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                true, false, false, true, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, true, false, false, true, false, false, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, true, false, false, false, false, false, false, true, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, true, false, true, false, false, false, false, true, true,
                true, true,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, true, false, false, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, false, true, false, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, false, false, true, false, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, false, false, false, true, false, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, false, false, false, false, true, false, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, false,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, true,
                false, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, true, false,
                true, false,
            ],
        },
        array::<bool, 17> {
            __elems: [
                false, false, false, false, false, false, false, false, true, false, false, false, false, false, false,
                false, true,
            ],
        },
    ],
});

/// The "public" accessor for looking up subtyping of standard types.
#[inline]
pub unsafe fn subtype_lookup(sub: StandardType, super_: StandardType) -> bool {
    // Note: this implementation strikes a compromise between time and space.
    // We could put everything into the lookup map, but that would significantly
    // increase its size (at the time of this writing: by about 4x), with
    // mostly-sparse additional entries.
    if matches!(sub, StandardType::Bottom) {
        return true;
    }
    if matches!(super_, StandardType::Top) {
        return true;
    }
    let sub_condensed = condensed_index(sub);
    if sub_condensed == NOT_RELATED_SENTINEL {
        return sub == super_;
    }
    let super_condensed = condensed_index(super_);
    if super_condensed == NOT_RELATED_SENTINEL {
        return false;
    }
    *SUBTYPE_LOOKUP_MAP2.p().index(sub_condensed as usize).index(super_condensed as usize)
}

/// A 2D map (type, type) -> type caching the lowest common supertype.
/// Keyed by "condensed" indices to save space.
pub static COMMON_ANCESTOR_LOOKUP_MAP: rt::Const<array<array<StandardType, 17>, 17>> =
    rt::Const::new(array::<array<StandardType, 17>, 17> {
        __elems: [
            array::<StandardType, 17> {
                __elems: [
                    StandardType::ExternString,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::ExternString,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Extern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::NoCont,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Cont,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::NoExn,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Exn,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::ExternString,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::NoExtern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Extern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::NoFunc,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Func,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::NoWaitqueue,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Waitqueue,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::None,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Eq,
                    StandardType::Struct,
                    StandardType::Array,
                    StandardType::String,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Func,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Func,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Any,
                    StandardType::Any,
                    StandardType::Any,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Extern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Extern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Extern,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Exn,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Exn,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Cont,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Cont,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Waitqueue,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Waitqueue,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Eq,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Eq,
                    StandardType::Eq,
                    StandardType::Eq,
                    StandardType::Any,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Struct,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Eq,
                    StandardType::Struct,
                    StandardType::Eq,
                    StandardType::Any,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Array,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Eq,
                    StandardType::Eq,
                    StandardType::Array,
                    StandardType::Any,
                ],
            },
            array::<StandardType, 17> {
                __elems: [
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::String,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Top,
                    StandardType::Any,
                    StandardType::Any,
                    StandardType::Any,
                    StandardType::String,
                ],
            },
        ],
    });

/// The "public" accessor for looking up common supertypes of standard types.
#[inline]
pub unsafe fn common_ancestor_lookup(t1: StandardType, t2: StandardType) -> StandardType {
    if matches!(t1, StandardType::Bottom) {
        return t2;
    }
    if matches!(t2, StandardType::Bottom) {
        return t1;
    }
    if matches!(t1, StandardType::Top) {
        return t1;
    }
    if matches!(t2, StandardType::Top) {
        return t2;
    }
    let t1_condensed = condensed_index(t1);
    if t1_condensed == NOT_RELATED_SENTINEL {
        return if t2 == t1 { t1 } else { StandardType::Top };
    }
    let t2_condensed = condensed_index(t2);
    if t2_condensed == NOT_RELATED_SENTINEL {
        return StandardType::Top;
    }
    *COMMON_ANCESTOR_LOOKUP_MAP.p().index(t1_condensed as usize).index(t2_condensed as usize)
}

//
// Null-related things.

pub unsafe fn null_sentinel_impl(type_: HeapType) -> HeapType {
    let standard = upcast_to_standard_type(type_.base);
    for candidate in rt::values_in(NULL_SENTINEL_IMPL_CANDIDATES.p()) {
        if subtype_lookup(candidate, standard) {
            return HeapType::generic(to_generic_kind(candidate), type_.is_shared());
        }
    }
    if type_.is_string_view() {
        // TODO(12868): This special case reflects unresolved discussion. If string
        // views aren't nullable, they shouldn't really show up here at all.
        return type_;
    }
    unreachable!()
}

pub static NULL_SENTINEL_IMPL_CANDIDATES: rt::Const<[StandardType; 6]> = rt::Const::new([
    StandardType::NoCont,
    StandardType::NoExn,
    StandardType::NoExtern,
    StandardType::NoFunc,
    StandardType::NoWaitqueue,
    StandardType::None,
]);

pub unsafe fn is_generic_subtype_of_indexed_types(type_: ValueTypeBase) -> bool {
    // DCHECK(type.is_generic());
    let kind = to_generic_kind(type_.standard_type());
    is_null_kind(kind) || kind == generic_kind::BOTTOM
}

pub unsafe fn valid_subtype_definition(
    subtype_index: ModuleTypeIndex,
    supertype_index: ModuleTypeIndex,
    module: Ptr<WasmModule>,
) -> bool {
    let subtype = module.type_(subtype_index);
    let supertype = module.type_(supertype_index);
    if subtype.kind != supertype.kind {
        return false;
    }
    if supertype.is_final {
        return false;
    }
    if !eq(subtype.is_shared, supertype.is_shared) {
        return false;
    }
    match subtype.kind {
        TypeDefinition::FUNCTION => return valid_function_subtype_definition(subtype_index, supertype_index, module),
        TypeDefinition::STRUCT => return valid_struct_subtype_definition(subtype_index, supertype_index, module),
        TypeDefinition::ARRAY => return valid_array_subtype_definition(subtype_index, supertype_index, module),
        TypeDefinition::CONT => return valid_continuation_subtype_definition(subtype_index, supertype_index, module),
        _ => {}
    }
    unreachable!()
}

/// Common parts of the implementation for ValueType and CanonicalValueType.
pub unsafe fn is_subtype_of_common_impl(subtype: ValueTypeBase, supertype: ValueTypeBase) -> optional_2<bool> {
    rt::dcheck!(!subtype.is_numeric() && !supertype.is_numeric());
    if subtype.is_bottom() {
        return optional_2::from_value(true);
    }
    if !eq(subtype.is_shared(), supertype.is_shared()) {
        return optional_2::from_value(false);
    }
    if subtype.can_be_i31() && !supertype.can_be_i31() {
        return optional_2::from_value(false);
    }
    if supertype.has_index() {
        if subtype.has_index() {
            // Only exact types can possibly be subtypes of other exact types.
            if supertype.is_exact() && !subtype.is_exact() {
                return optional_2::from_value(false);
            }
            // If both types are indexed, the specialized implementations need to
            // take care of it.
            return optional_2::new();
        }
        // Subtype is generic. It can only be a subtype if it is a none-type.
        if !is_generic_subtype_of_indexed_types(subtype) {
            return optional_2::from_value(false);
        }
    }
    optional_2::from_value(subtype_lookup(upcast_to_standard_type(subtype), upcast_to_standard_type(supertype)))
}

#[inline(never)]
pub unsafe fn is_subtype_of_impl_heap_type(
    subtype: HeapType,
    supertype: HeapType,
    sub_module: Ptr<WasmModule>,
    super_module: Ptr<WasmModule>,
) -> bool {
    rt::dcheck!(!subtype.eq(supertype) || sub_module != super_module);
    let result = is_subtype_of_common_impl(subtype.base, supertype.base);
    if result.has_value() {
        return *result.value_mut();
    }
    rt::dcheck!(subtype.base.has_index() && supertype.base.has_index());
    let mut sub_index = subtype.ref_index();
    let super_canon = super_module.canonical_type_id(supertype.ref_index());
    // Comparing canonicalized type indices handles both different modules
    // and different recgroups in the same module.
    if supertype.is_exact() {
        return sub_module.canonical_type_id(sub_index).eq(super_canon);
    }
    loop {
        if sub_module.canonical_type_id(sub_index).eq(super_canon) {
            return true;
        }
        sub_index = sub_module.supertype(sub_index);
        if !sub_index.valid() {
            break;
        }
    }
    false
}

#[inline(never)]
pub unsafe fn is_subtype_of_impl_value_type(
    subtype: ValueType,
    supertype: ValueType,
    sub_module: Ptr<WasmModule>,
    super_module: Ptr<WasmModule>,
) -> bool {
    // Note: it seems tempting to handle <top> and the numeric types
    // with the lookup-based mechanism we'll ultimately call. But that would
    // require guarding the checks for nullability and sharedness behind
    // checks for being reftypes, so it would end up being more complicated,
    // not less.
    if supertype.is_top() {
        return true;
    }
    if subtype.is_numeric() {
        return subtype.eq(supertype);
    }
    if supertype.is_numeric() {
        return subtype.is_bottom();
    }
    if subtype.is_nullable() && !supertype.is_nullable() {
        return false;
    }
    let sub_heap = subtype.heap_type();
    let super_heap = supertype.heap_type();
    if sub_heap.eq(super_heap) && sub_module == super_module {
        return true;
    }
    is_subtype_of_impl_heap_type(sub_heap, super_heap, sub_module, super_module)
}

#[inline(never)]
pub unsafe fn is_subtype_of_impl(subtype: CanonicalValueType, supertype: CanonicalValueType) -> bool {
    rt::dcheck!(!subtype.eq(supertype)); // Caller has checked.
    if supertype.is_top() {
        return true;
    }
    if subtype.is_numeric() {
        return false;
    }
    if supertype.is_numeric() {
        return subtype.is_bottom();
    }
    if subtype.is_nullable() && !supertype.is_nullable() {
        return false;
    }
    let result = is_subtype_of_common_impl(subtype.base, supertype.base);
    if result.has_value() {
        return *result.value_mut();
    }
    rt::dcheck!(subtype.base.has_index() && supertype.base.has_index());
    let sub_index = subtype.ref_index();
    let super_index = supertype.ref_index();
    // Can happen despite subtype != supertype, e.g. when nullability differs.
    if sub_index.eq(super_index) {
        return true;
    }
    if supertype.is_exact() {
        return false;
    }
    get_type_canonicalizer().is_heap_subtype(sub_index, super_index)
}

/// Checks if type1, defined in module1, is equivalent with type2, defined in
/// module2.
/// Type equivalence (~) is described by the following rules:
/// - Two numeric or generic types are equivalent iff they are equal.
/// - Two indexed heap types are equivalent iff they are iso-recursively
///   equivalent (aka their canonicalized indices are equal).
#[inline(never)]
pub unsafe fn equivalent_types(type1: ValueType, type2: ValueType, module: Ptr<WasmModule>) -> bool {
    if type1.eq(type2) {
        return true;
    }
    if !type1.has_index() || !type2.has_index() {
        return type1.eq(type2);
    }
    if type1.nullability() != type2.nullability() {
        return false;
    }
    if type1.can_be_i31() != type2.can_be_i31() {
        return false;
    }
    if type1.is_exact() != type2.is_exact() {
        return false;
    }
    rt::dcheck!(
        type1.base.has_index()
            && module.has_type(type1.ref_index())
            && type2.base.has_index()
            && module.has_type(type2.ref_index())
    );
    equivalent_indices(type1.ref_index(), type2.ref_index(), module)
}

#[inline(never)]
pub unsafe fn equivalent_types_with_module2(
    type1: ValueType,
    type2: ValueType,
    module1: Ptr<WasmModule>,
    module2: Ptr<WasmModule>,
) -> bool {
    if type1.eq(type2) && module1 == module2 {
        return true;
    }
    if !type1.has_index() || !type2.has_index() {
        return type1.eq(type2);
    }
    if type1.nullability() != type2.nullability() {
        return false;
    }
    if type1.can_be_i31() != type2.can_be_i31() {
        return false;
    }
    if type1.is_exact() != type2.is_exact() {
        return false;
    }
    rt::dcheck!(
        type1.base.has_index()
            && module1.has_type(type1.ref_index())
            && type2.base.has_index()
            && module2.has_type(type2.ref_index())
    );
    module1.canonical_type_id(type1.ref_index()).eq(module2.canonical_type_id(type2.ref_index()))
}

/// Returns the least common ancestor of two type indices, as a type index in
/// {module1}.
pub unsafe fn common_ancestor(type1: HeapType, type2: HeapType, module: Ptr<WasmModule>) -> HeapType {
    rt::dcheck!(type1.base.has_index() && type2.base.has_index());
    let both_shared = type1.is_shared();
    if !eq(both_shared, type2.is_shared()) {
        return HeapType { base: WASM_TOP.base.base };
    }
    let mut type_index1 = type1.ref_index();
    let mut type_index2 = type2.ref_index();
    let mut depth1 = get_subtyping_depth(module, type_index1);
    let mut depth2 = get_subtyping_depth(module, type_index2);
    while depth1 > depth2 {
        type_index1 = module.supertype(type_index1);
        depth1 -= 1;
    }
    while depth2 > depth1 {
        type_index2 = module.supertype(type_index2);
        depth2 -= 1;
    }
    rt::dcheck!(!type_index1.eq(NO_SUPER_TYPE));
    rt::dcheck!(!type_index2.eq(NO_SUPER_TYPE));
    while !type_index1.eq(NO_SUPER_TYPE) && !equivalent_indices(type_index1, type_index2, module) {
        type_index1 = module.supertype(type_index1);
        type_index2 = module.supertype(type_index2);
    }
    rt::dcheck!(type_index1.eq(NO_SUPER_TYPE) == type_index2.eq(NO_SUPER_TYPE));
    let kind1 = type1.ref_type_kind();
    if !type_index1.eq(NO_SUPER_TYPE) {
        rt::dcheck!(kind1 == type2.base.ref_type_kind());
        return HeapType::index(type_index1, both_shared, kind1, Exactness::AnySubtype);
    }
    // No indexed type was found as common ancestor, so we can treat both types
    // as generic.
    let generic_ancestor =
        common_ancestor_lookup(upcast_to_standard_type(type1.base), upcast_to_standard_type(type2.base));
    HeapType::generic(to_generic_kind(generic_ancestor), both_shared)
}

/// Returns the least common ancestor of an abstract heap type {type1}, and
/// another heap type {type2}.
pub unsafe fn common_ancestor_with_abstract(heap1: HeapType, heap2: HeapType) -> HeapType {
    rt::dcheck!(heap1.base.is_abstract_ref());
    let is_shared = heap1.is_shared();
    if !eq(is_shared, heap2.is_shared()) {
        return HeapType { base: WASM_TOP.base.base };
    }
    // If {heap2} is an indexed type, then {heap1} could be a subtype of it if
    // it is a none-type. In that case, {heap2} is the common ancestor.
    let is_sub = is_subtype_of_common_impl(heap1.base, heap2.base);
    // DCHECK(is_sub.has_value());  // Guaranteed by {heap1.is_abstract_ref()}.
    if *is_sub.value_mut() {
        return heap2;
    }
    // Otherwise, we can treat {heap2} like its generic supertype (e.g. any
    // indexed struct is "rounded up" to structref).
    let generic_ancestor =
        common_ancestor_lookup(upcast_to_standard_type(heap1.base), upcast_to_standard_type(heap2.base));
    HeapType::generic(to_generic_kind(generic_ancestor), is_shared)
}

pub unsafe fn union_exactness(type1: HeapType, type2: HeapType, module: Ptr<WasmModule>) -> Exactness {
    // The union of two types could be exact in these cases:
    // - if both types are exact and the same type index
    // - if one type is an exact indexed type, and the other is the matching
    //   none-type.
    if type1.is_exact() {
        if type2.is_exact() {
            let same = equivalent_indices(type1.ref_index(), type2.ref_index(), module);
            return if same { Exactness::Exact } else { Exactness::AnySubtype };
        }
        // Possibly compatible, actual subtyping check will follow.
        if type2.is_none_type() {
            return Exactness::Exact;
        }
    } else if type2.is_exact() {
        if type1.is_none_type() {
            return Exactness::Exact;
        }
    }
    Exactness::AnySubtype
}

pub unsafe fn union_(type1: ValueType, type2: ValueType, module: Ptr<WasmModule>) -> TypeInModule {
    if WASM_TOP.eq(type1) || WASM_TOP.eq(type2) {
        return TypeInModule::with_type(WASM_TOP.to_value_type(), module);
    }
    if WASM_BOTTOM.eq(type1) {
        return TypeInModule::with_type(type2, module);
    }
    if WASM_BOTTOM.eq(type2) {
        return TypeInModule::with_type(type1, module);
    }
    if !type1.is_ref() || !type2.is_ref() {
        return TypeInModule::with_type(if type1.eq(type2) { type1 } else { WASM_TOP.to_value_type() }, module);
    }
    let nullability: Nullability =
        if type1.is_nullable() || type2.is_nullable() { Nullability::Nullable } else { Nullability::NonNullable };
    let can_be_i31 = type1.can_be_i31() || type2.can_be_i31();
    let heap1 = type1.heap_type().as_non_i31();
    let heap2 = type2.heap_type().as_non_i31();
    let exactness = union_exactness(heap1, heap2, module);
    if heap1.eq(heap2) {
        return TypeInModule::with_type(
            type1.as_nullable(nullability).as_can_be_i31(can_be_i31).as_exact_if_indexed(exactness),
            module,
        );
    }
    let result_type: HeapType = if heap1.is_abstract_ref() {
        common_ancestor_with_abstract(heap1, heap2)
    } else if heap2.is_abstract_ref() {
        common_ancestor_with_abstract(heap2, heap1)
    } else {
        common_ancestor(heap1, heap2, module)
    };
    // The type could only be kBottom if the input was kBottom but any kBottom
    // HeapType should be "normalized" to WASM_BOTTOM ValueType.
    rt::dcheck!(!result_type.eq(WASM_BOTTOM.to_heap_type()));
    if result_type.is_top() {
        return TypeInModule::with_type(WASM_TOP.to_value_type(), module);
    }
    TypeInModule::with_type(
        ValueType::ref_maybe_null(result_type, nullability).as_can_be_i31(can_be_i31).as_exact(exactness),
        module,
    )
}

pub unsafe fn intersection(type1: ValueType, type2: ValueType, module: Ptr<WasmModule>) -> TypeInModule {
    if WASM_TOP.eq(type1) {
        return TypeInModule::with_type(type2, module);
    }
    if WASM_TOP.eq(type2) {
        return TypeInModule::with_type(type1, module);
    }
    if !type1.is_ref() || !type2.is_ref() {
        return TypeInModule::with_type(if type1.eq(type2) { type1 } else { WASM_BOTTOM.to_value_type() }, module);
    }
    if !eq(type1.is_shared(), type2.is_shared()) {
        return TypeInModule::with_type(WASM_BOTTOM.to_value_type(), module);
    }
    let nullability: Nullability =
        if type1.is_nullable() && type2.is_nullable() { Nullability::Nullable } else { Nullability::NonNullable };
    let can_be_i31 = type1.can_be_i31() && type2.can_be_i31();
    let heap1 = type1.heap_type().as_non_i31();
    let heap2 = type2.heap_type().as_non_i31();
    // A none-type without null and without i31 is uninhabited.
    if matches!(nullability, Nullability::NonNullable) && !can_be_i31 && (heap1.is_none_type() || heap2.is_none_type())
    {
        return TypeInModule::with_type(WASM_BOTTOM.to_value_type(), module);
    }
    if is_heap_subtype_of(heap1, heap2, module) {
        return TypeInModule::with_type(type1.as_nullable(nullability).as_can_be_i31(can_be_i31), module);
    }
    if is_heap_subtype_of(heap2, heap1, module) {
        return TypeInModule::with_type(type2.as_nullable(nullability).as_can_be_i31(can_be_i31), module);
    }
    if matches!(nullability, Nullability::NonNullable) && !can_be_i31 {
        return TypeInModule::with_type(WASM_BOTTOM.to_value_type(), module);
    }
    // Check for common null/none representation.
    let null_type1 = to_null_sentinel(TypeInModule::with_type(type1, module));
    if null_type1.eq(to_null_sentinel(TypeInModule::with_type(type2, module))) {
        return TypeInModule::with_type(null_type1.as_nullable(nullability).as_can_be_i31(can_be_i31), module);
    }
    TypeInModule::with_type(WASM_BOTTOM.to_value_type(), module)
}

/// Returns the matching abstract null type (none, nofunc, noextern, ...).
pub unsafe fn to_null_sentinel(type_: TypeInModule) -> ValueType {
    let null_heap = null_sentinel_impl(type_.type_.heap_type());
    rt::dcheck!(is_heap_subtype_of(null_heap, type_.type_.heap_type(), type_.module));
    ValueType::ref_null(null_heap)
}

/// Returns the matching top type (any, func, extern, ...).
pub unsafe fn to_top_type(type_: ValueType) -> ValueType {
    let standard = upcast_to_standard_type(type_.base);
    for candidate in rt::values_in(TO_TOP_TYPE_CANDIDATES.p()) {
        if subtype_lookup(standard, candidate) {
            return ValueType::generic(to_generic_kind(candidate), Nullability::Nullable, type_.is_shared());
        }
    }
    if type_.is_string_view() {
        // TODO(12868): Unresolved discussion.
        return WASM_TOP.to_value_type();
    }
    unreachable!()
}

pub static TO_TOP_TYPE_CANDIDATES: rt::Const<[StandardType; 6]> = rt::Const::new([
    StandardType::Func,
    StandardType::Any,
    StandardType::Extern,
    StandardType::Exn,
    StandardType::Cont,
    StandardType::Waitqueue,
]);

pub unsafe fn is_same_type_hierarchy(type1: HeapType, type2: HeapType) -> bool {
    null_sentinel_impl(type1).eq(null_sentinel_impl(type2))
}
