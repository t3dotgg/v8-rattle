//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::lib::__utility::element_count::__element_count;
use crate::lib::string::string;
use crate::src::torque::ast::{Declaration, Expression, GenericParameter, Identifier, Statement, TypeExpression};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::{Declarable, ExternMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::Type;

// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
// of invoking it on every object individually.
#[inline]
pub unsafe fn __constexpr_memcmp_equal_const_Type_ptr_const_Type_ptr(
    __lhs: *const *const Type,
    __rhs: *const *const Type,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<*const Type>()))
        == 0
}

#[inline]
pub unsafe fn __constexpr_memmove_dffe(
    __dest: *mut *const JsonObject,
    __src: *mut *const JsonObject,
    __n: __element_count,
) -> *mut *const JsonObject {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*const JsonObject>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2276(
    __dest: *mut *const JsonObject,
    __src: *const *const JsonObject,
    __n: __element_count,
) -> *mut *const JsonObject {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*const JsonObject>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_1c13(
    __dest: *mut *const ExternMacro,
    __src: *mut *const ExternMacro,
    __n: __element_count,
) -> *mut *const ExternMacro {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*const ExternMacro>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_b1992(
    __dest: *mut *const Type,
    __src: *mut *const Type,
    __n: __element_count,
) -> *mut *const Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*const Type>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_51072(
    __dest: *mut *const Type,
    __src: *const *const Type,
    __n: __element_count,
) -> *mut *const Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*const Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_string_ptr_string_ptr(
    __dest: *mut *mut string,
    __src: *mut *mut string,
    __n: __element_count,
) -> *mut *mut string {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut string>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_81cb(
    __dest: *mut *mut Binding_LocalLabel,
    __src: *const *mut Binding_LocalLabel,
    __n: __element_count,
) -> *mut *mut Binding_LocalLabel {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Binding_LocalLabel>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Block_ptr_ptr_Block_ptr_ptr(
    __dest: *mut *mut *mut Block,
    __src: *mut *mut *mut Block,
    __n: __element_count,
) -> *mut *mut *mut Block {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut Block>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Block_ptr_Block_ptr(
    __dest: *mut *mut Block,
    __src: *mut *mut Block,
    __n: __element_count,
) -> *mut *mut Block {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Block>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Block_ptr_const_Block_ptr(
    __dest: *mut *mut Block,
    __src: *const *mut Block,
    __n: __element_count,
) -> *mut *mut Block {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Block>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Declarable_ptr_5d97(
    __dest: *mut *mut Declarable,
    __src: *const *mut Declarable,
    __n: __element_count,
) -> *mut *mut Declarable {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Declarable>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Declaration_ptr_Declaration_ptr(
    __dest: *mut *mut Declaration,
    __src: *mut *mut Declaration,
    __n: __element_count,
) -> *mut *mut Declaration {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Declaration>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Declaration_ptr_1c89(
    __dest: *mut *mut Declaration,
    __src: *const *mut Declaration,
    __n: __element_count,
) -> *mut *mut Declaration {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Declaration>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_e6b5(
    __dest: *mut DefinitionLocation,
    __src: *const DefinitionLocation,
    __n: __element_count,
) -> *mut DefinitionLocation {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DefinitionLocation>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Expression_ptr_3b49(
    __dest: *mut *mut Expression,
    __src: *const *mut Expression,
    __n: __element_count,
) -> *mut *mut Expression {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Expression>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_GenericParameter_6a45(
    __dest: *mut GenericParameter,
    __src: *const GenericParameter,
    __n: __element_count,
) -> *mut GenericParameter {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<GenericParameter>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Identifier_ptr_Identifier_ptr(
    __dest: *mut *mut Identifier,
    __src: *mut *mut Identifier,
    __n: __element_count,
) -> *mut *mut Identifier {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Identifier>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Identifier_ptr_3811(
    __dest: *mut *mut Identifier,
    __src: *const *mut Identifier,
    __n: __element_count,
) -> *mut *mut Identifier {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Identifier>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SourceId_const_SourceId(
    __dest: *mut SourceId,
    __src: *const SourceId,
    __n: __element_count,
) -> *mut SourceId {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<SourceId>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Statement_ptr_2338(
    __dest: *mut *mut Statement,
    __src: *const *mut Statement,
    __n: __element_count,
) -> *mut *mut Statement {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Statement>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Symbol_ptr_const_Symbol_ptr(
    __dest: *mut *mut Symbol,
    __src: *const *mut Symbol,
    __n: __element_count,
) -> *mut *mut Symbol {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Symbol>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_aaaa(
    __dest: *mut *mut TypeExpression,
    __src: *const *mut TypeExpression,
    __n: __element_count,
) -> *mut *mut TypeExpression {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut TypeExpression>()),
    );
    __dest
}
