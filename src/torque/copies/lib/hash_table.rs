// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::lib::hash_table::{
    HashConstIteratorBlock, HashConstIteratorMacro, HashConstIteratorString_2, HashIteratorBlock,
    HashIteratorClassType, HashIteratorMacro, HashIteratorString, HashIteratorString_7, HashNodeBaseBlock,
    HashNodeBaseClassType, HashNodeBaseMacro, HashNodeBaseString_11, HashNodeBaseString_13, HashNodeBaseString_8,
    HashNodeI8CharTraits, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeSourcePosition, HashNodeType,
    HashNodeUsizeCallable, HashNodeUsizeUsize, HashTableBlockBlock, HashTableBoolString, HashTableBuiltinPointerType,
    HashTableCallable, HashTableClassType, HashTableDeclarable, HashTableEmplaceUniqueClosureBlockPtrBlock,
    HashTableEmplaceUniqueClosureBlockPtrBlock_2, HashTableEmplaceUniqueClosureCallable,
    HashTableEmplaceUniqueClosureCallable_2, HashTableEmplaceUniqueClosureClassTypePtr,
    HashTableEmplaceUniqueClosureClassTypePtr_2, HashTableEmplaceUniqueClosureExpressionPtrMoveTuple,
    HashTableEmplaceUniqueClosureExpressionPtrMoveTuple_2, HashTableEmplaceUniqueClosureMacro,
    HashTableEmplaceUniqueClosureMacro_2, HashTableEmplaceUniqueClosureStringBasicStringString,
    HashTableEmplaceUniqueClosureStringBasicStringString_2,
    HashTableEmplaceUniqueClosureStringHashValueTypeStringBasicString,
    HashTableEmplaceUniqueClosureStringMoveTupleBool, HashTableEmplaceUniqueClosureStringMoveTupleBool_2,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize, HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2,
    HashTableI8CharTraits, HashTableIdentifierExpression, HashTableInstanceTypeTree, HashTableLocalLabel,
    HashTableLocalValue, HashTableMacro, HashTableSourcePosition, HashTableStringBasicStringString, HashTableType,
    HashTableUnionType, HashTableUsizeCallable, HashTableUsizeDeclarable, HashTableUsizeField, HashTableUsizeString,
    HashTableUsizeUsizeHashValueType, HashTableUsizeValue, __bucket_list_deallocator, __constrain_hash,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2,
    eq,
};
use crate::lib::math::ceil;
use crate::lib::memory::{
    AllocatorStringHashValueTypeHashNodeDeclarable, AllocatorStringHashValueTypeHashNodeString,
    AllocatorStringHashValueTypeHashNodeUsize, UniquePtrBasicString_11, UniquePtrBasicString_13,
    UniquePtrBasicString_8, UniquePtrBlockPtrHashNode, UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray,
    UniquePtrCallable, UniquePtrClassTypePtrHashNode, UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField, UniquePtrMacroPtrHashNode,
    UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray, UniquePtrStringHashNode,
    UniquePtrStringHashNodePtrHashNodeBasePtrArray, UniquePtrStringHashValueTypeHashNodeString,
    UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9, UniquePtrUsizeHashValueTypeHashNodeUsize,
    __destroy_at, allocator, allocator_traits,
};
use crate::lib::string::{__string_hash, basic_string};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::unordered_map::{UnorderedMapEqualI8CharTraitsUsize, UnorderedMapHasherI8CharTraitsUsize};
use crate::lib::utility::{
    PairCallablePtrHashValueTypeHashNodePtrHashIterator, PairExpression, PairStringBasicStringConstDeclarable,
    PairStringBasicStringConstStringBasicStringConst, PairStringBasicStringConstUsize,
    PairStringHashNodePtrHashIterator, PairUsizeHashValueTypeHashNodePtrHashIterator_7, pair, piecewise_construct_t,
};
use crate::lib::vector::VectorTypePtrAllocator;
use crate::opaque::{HashValueTypeDeclarable, HashValueTypeStringString, HashValueTypeUsizeString};
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::memory::__construct_at_string___hash_value_type___hash_node_allocator_ref;
use crate::src::torque::copies::lib::utility::{
    __try_key_extraction_block, __try_key_extraction_callable, __try_key_extraction_class_type,
    __try_key_extraction_emplace_unique_closure_expression,
    __try_key_extraction_emplace_unique_closure_string_move_tuple, __try_key_extraction_macro,
    __try_key_extraction_string_emplace_unique_closure, __try_key_extraction_usize,
};
use crate::src::torque::declarable::{Callable, Declarable, Macro};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{ClassType, Field, Type};

impl HashNodeInstanceTypeTree {
    #[inline]
    pub unsafe fn construct_instance_type_tree(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const *const ClassType>,
        __args_5: tuple_5,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_class_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl HashNodeIdentifier {
    #[inline]
    pub unsafe fn construct_identifier_expression_ptr_move_tuple(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut *const Expression>,
        __args_5: tuple_5,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_expression_expression_ptr_move_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn construct_identifier_expression_ptr_tuple(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const *const Expression>,
        __args_5: tuple_5,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_expression_expression_ptr_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl __hash_node<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst> {
    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeString,
        __args: *const PairStringBasicStringConstStringBasicStringConst,
    ) {
        *(this as *mut HashNodeBaseString_8) =
            HashNodeBaseString_8::with_next(std::ptr::null_mut::<HashNodeBaseString_8>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeString>::construct_string_pair_string_pair(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node<HashValueTypeUsizeString, PairStringBasicStringConstUsize> {
    #[inline]
    pub unsafe fn construct_usize_2(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeUsize,
        __args: piecewise_construct_t,
        __args_4: tuple<*const basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseString_13) =
            HashNodeBaseString_13::with_next(std::ptr::null_mut::<HashNodeBaseString_13>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeUsize>::construct_allocator_ref_string(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl HashNodeType {
    #[inline]
    pub unsafe fn construct_type(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const VectorTypePtrAllocator>,
        __args_5: tuple_5,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_ref_tuple_pair_6::<VectorTypePtrAllocator, Type>(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl __hash_node_destructor<AllocatorStringHashValueTypeHashNodeDeclarable> {
    #[inline]
    pub unsafe fn call_string___hash_value_type___hash_node_allocator(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringHashValueTypeHashNodeDeclarable>::destroy_string_pair::<*mut Declarable>(
                *(*this).__na,
                __hash_node::<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>::__get_value(__p),
            );
            __destroy_at::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringHashValueTypeHashNodeDeclarable>::deallocate_allocator_ref(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl HashTableClassType {
    #[inline]
    pub unsafe fn __emplace_unique_class_type(
        this: *mut Self,
        __args: *mut *const ClassType,
    ) -> pair<HashIteratorClassType, bool> {
        __try_key_extraction_class_type(
            HashTableEmplaceUniqueClosureClassTypePtr { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureClassTypePtr_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableMacro {
    #[inline]
    pub unsafe fn __emplace_unique_macro(
        this: *mut Self,
        __args: *const *const Macro,
    ) -> pair<HashIteratorMacro, bool> {
        __try_key_extraction_macro(
            HashTableEmplaceUniqueClosureMacro { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureMacro_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_macro(this: *mut Self, __k: *const *const Macro) -> HashIteratorMacro {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd =
                *UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseMacro::__hash(nd) == hash
                        || __constrain_hash(HashNodeBaseMacro::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseMacro::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_3(
                            *__hash_node::<*const Macro, *const Macro>::__get_value(HashNodeBaseMacro::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashIteratorMacro::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __erase_unique_macro(this: *mut Self, __k: *const *const Macro) -> usize {
        let i: HashIteratorMacro = Self::find_macro(this, __k);
        if eq::<*const Macro, *const Macro>(i, Self::end(this)) {
            return 0;
        }
        Self::erase_ptr___hash_node_ptr___hash_const_iterator(this, HashConstIteratorMacro::from___hash_node(i));
        1
    }
}

impl HashTableIdentifierExpression {
    #[inline]
    pub unsafe fn __emplace_unique_expression(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut *const Expression>,
        __args_3: *mut tuple_5,
    ) -> PairExpression {
        __try_key_extraction_emplace_unique_closure_expression(
            HashTableEmplaceUniqueClosureExpressionPtrMoveTuple { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureExpressionPtrMoveTuple_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn find_const_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_const_iterator<*mut HashNodeIdentifier> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call_x(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeIdentifier>::__hash(nd)
                        || __constrain_hash(__hash_node_base::<*mut HashNodeIdentifier>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeIdentifier>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_ptr_pair_2(
                            *HashNodeIdentifier::__get_value(__hash_node_base::<*mut HashNodeIdentifier>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableBoolString {
    #[inline]
    pub unsafe fn __emplace_unique_string_move_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> pair<HashIteratorString, bool> {
        __try_key_extraction_emplace_unique_closure_string_move_tuple(
            HashTableEmplaceUniqueClosureStringMoveTupleBool { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureStringMoveTupleBool_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl HashTableUsizeUsizeHashValueType {
    #[inline]
    pub unsafe fn __emplace_unique_usize___hash_value_type(
        this: *mut Self,
        __args: *mut pair<usize, usize>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_7 {
        __try_key_extraction_usize(
            HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_usize___hash_value_type(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_iterator<*mut HashNodeUsizeUsize> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call_x_usize(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_usize(
                            *HashNodeUsizeUsize::__get_value(__hash_node_base::<*mut HashNodeUsizeUsize>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableUsizeCallable {
    #[inline]
    pub unsafe fn __emplace_unique_callable(
        this: *mut Self,
        __args: *mut pair<*mut Callable, usize>,
    ) -> PairCallablePtrHashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_callable(
            HashTableEmplaceUniqueClosureCallable { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureCallable_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_callable(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_iterator<*mut HashNodeUsizeCallable> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call_x(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeUsizeCallable::__get_value(
                                __hash_node_base::<*mut HashNodeUsizeCallable>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableI8CharTraits {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> PairStringHashNodePtrHashIterator {
        __try_key_extraction_string_emplace_unique_closure(
            HashTableEmplaceUniqueClosureStringBasicStringString { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureStringBasicStringString_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_const_string_basic_string(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __hash_const_iterator<*mut HashNodeI8CharTraits> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*(Self::hash_function_const(this) as *const __string_hash)).call(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd =
                *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd)
                        || __constrain_hash(__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_string(
                            HashNodeI8CharTraits::__get_value(__hash_node_base::<*mut HashNodeI8CharTraits>::__upcast(
                                nd,
                            )),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableBlockBlock {
    #[inline]
    pub unsafe fn __emplace_unique_block(this: *mut Self, __args: *const *mut Block) -> pair<HashIteratorBlock, bool> {
        __try_key_extraction_block(
            HashTableEmplaceUniqueClosureBlockPtrBlock { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureBlockPtrBlock_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_block(this: *mut Self, __k: *const *mut Block) -> HashIteratorBlock {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd =
                *UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseBlock::__hash(nd) == hash
                        || __constrain_hash(HashNodeBaseBlock::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseBlock::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_ptr(
                            *__hash_node::<*mut Block, *mut Block>::__get_value(HashNodeBaseBlock::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashIteratorBlock::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __erase_unique_block(this: *mut Self, __k: *const *mut Block) -> usize {
        let i: HashIteratorBlock = Self::find_block(this, __k);
        if eq::<*mut Block, *mut Block>(i, Self::end(this)) {
            return 0;
        }
        Self::erase_ptr___hash_node_ptr___hash_const_iterator(this, HashConstIteratorBlock::from___hash_node(i));
        1
    }
}

impl HashTableEmplaceUniqueClosureClassTypePtr {
    #[inline]
    pub unsafe fn call_class_type(
        this: *const Self,
        __key: *const *const ClassType,
        __args2: *mut *const ClassType,
    ) -> pair<HashIteratorClassType, bool> {
        let hash: usize = (*HashTableClassType::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = HashTableClassType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseClassType>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseClassType::__hash(nd) == hash
                            || __constrain_hash(HashNodeBaseClassType::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseClassType::__hash(nd) == hash
                            && (*HashTableClassType::key_eq((*this).this_)).call_3(
                                *__hash_node::<*const ClassType, *const ClassType>::__get_value(
                                    HashNodeBaseClassType::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrClassTypePtrHashNode,
                    h = HashTableClassType::__construct_node_hash_usize::<*const ClassType>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableClassType::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableClassType::max_load_factor((*this).this_)
                {
                    HashTableClassType::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableClassType::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableClassType::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableClassType::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseClassType::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrClassTypePtrHashNode::arrow(&raw const h) as *mut HashNodeBaseClassType)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseClassType::__ptr(
                        UniquePtrClassTypePtrHashNode::get(&raw const h) as *mut HashNodeBaseClassType
                    );
                    // fix up __bucket_list_
                    *UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrClassTypePtrHashNode::arrow(&raw const h) as *mut HashNodeBaseClassType))
                        .__next
                        .is_null()
                    {
                        *UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                HashNodeBaseClassType::__hash(
                                    (*(UniquePtrClassTypePtrHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseClassType))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseClassType::__ptr(
                            UniquePtrClassTypePtrHashNode::get(&raw const h) as *mut HashNodeBaseClassType
                        );
                    }
                } else {
                    (*(UniquePtrClassTypePtrHashNode::arrow(&raw const h) as *mut HashNodeBaseClassType)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrClassTypePtrHashNode::get(&raw const h) as *mut HashNodeBaseClassType;
                }
                nd = UniquePtrClassTypePtrHashNode::release(&raw mut h) as *mut HashNodeBaseClassType;
                // increment size
                let p = HashTableClassType::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorClassType::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMacro {
    #[inline]
    pub unsafe fn call_macro(
        this: *const Self,
        __key: *const *const Macro,
        __args2: *const *const Macro,
    ) -> pair<HashIteratorMacro, bool> {
        let hash: usize = (*HashTableMacro::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = HashTableMacro::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseMacro>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseMacro::__hash(nd) == hash
                            || __constrain_hash(HashNodeBaseMacro::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseMacro::__hash(nd) == hash
                            && (*HashTableMacro::key_eq((*this).this_)).call_3(
                                *__hash_node::<*const Macro, *const Macro>::__get_value(HashNodeBaseMacro::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMacroPtrHashNode,
                    h = HashTableMacro::__construct_node_hash_usize::<*const *const Macro>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableMacro::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableMacro::max_load_factor((*this).this_)
                {
                    HashTableMacro::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableMacro::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableMacro::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableMacro::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseMacro::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMacroPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMacro)).__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseMacro::__ptr(
                        UniquePtrMacroPtrHashNode::get(&raw const h) as *mut HashNodeBaseMacro
                    );
                    // fix up __bucket_list_
                    *UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMacroPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMacro)).__next.is_null() {
                        *UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                HashNodeBaseMacro::__hash(
                                    (*(UniquePtrMacroPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMacro))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseMacro::__ptr(
                            UniquePtrMacroPtrHashNode::get(&raw const h) as *mut HashNodeBaseMacro
                        );
                    }
                } else {
                    (*(UniquePtrMacroPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMacro)).__next = (*pn).__next;
                    (*pn).__next = UniquePtrMacroPtrHashNode::get(&raw const h) as *mut HashNodeBaseMacro;
                }
                nd = UniquePtrMacroPtrHashNode::release(&raw mut h) as *mut HashNodeBaseMacro;
                // increment size
                let p = HashTableMacro::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorMacro::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueTypeStringBasicString {
    #[inline]
    pub unsafe fn call_string___hash_value_type(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const PairStringBasicStringConstStringBasicStringConst,
    ) -> pair<HashIteratorString_7, bool> {
        let hash: usize = (*HashTableStringBasicStringString::hash_function((*this).this_)).call_x_string_2(__key);
        let mut bc: usize = HashTableStringBasicStringString::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString_8>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrBasicString_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString_8::__hash(nd) == hash
                            || __constrain_hash(HashNodeBaseString_8::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString_8::__hash(nd) == hash
                            && (*HashTableStringBasicStringString::key_eq((*this).this_)).call_y_string_2(
                                __hash_node::<
                                    HashValueTypeStringString,
                                    PairStringBasicStringConstStringBasicStringConst,
                                >::__get_value(HashNodeBaseString_8::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashValueTypeHashNodeString,
                    h = HashTableStringBasicStringString::__construct_node_hash_string___hash_value_type(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableStringBasicStringString::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringString::max_load_factor((*this).this_)
                {
                    HashTableStringBasicStringString::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableStringBasicStringString::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringString::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringString::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBasicString_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseString_8::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringHashValueTypeHashNodeString::arrow(&raw const h) as *mut HashNodeBaseString_8))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseString_8::__ptr(UniquePtrStringHashValueTypeHashNodeString::get(
                        &raw const h,
                    ) as *mut HashNodeBaseString_8);
                    // fix up __bucket_list_
                    *UniquePtrBasicString_8::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrStringHashValueTypeHashNodeString::arrow(&raw const h)
                        as *mut HashNodeBaseString_8))
                        .__next
                        .is_null()
                    {
                        *UniquePtrBasicString_8::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                HashNodeBaseString_8::__hash(
                                    (*(UniquePtrStringHashValueTypeHashNodeString::arrow(&raw const h)
                                        as *mut HashNodeBaseString_8))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            HashNodeBaseString_8::__ptr(UniquePtrStringHashValueTypeHashNodeString::get(&raw const h)
                                as *mut HashNodeBaseString_8);
                    }
                } else {
                    (*(UniquePtrStringHashValueTypeHashNodeString::arrow(&raw const h) as *mut HashNodeBaseString_8))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrStringHashValueTypeHashNodeString::get(&raw const h) as *mut HashNodeBaseString_8;
                }
                nd = UniquePtrStringHashValueTypeHashNodeString::release(&raw mut h) as *mut HashNodeBaseString_8;
                // increment size
                let p = HashTableStringBasicStringString::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString_7::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize {
    #[inline]
    pub unsafe fn call_usize___hash_value_type(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, usize>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_7 {
        let hash: usize = (*HashTableUsizeUsizeHashValueType::hash_function((*this).this_)).call_x_usize(*__key);
        let mut bc: usize = HashTableUsizeUsizeHashValueType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                            && (*HashTableUsizeUsizeHashValueType::key_eq((*this).this_)).call_y_usize(
                                *HashNodeUsizeUsize::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizeUsize>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeUsize,
                    h = HashTableUsizeUsizeHashValueType::__construct_node_hash_usize::<pair<usize, usize>>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableUsizeUsizeHashValueType::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeUsizeHashValueType::max_load_factor((*this).this_)
                {
                    HashTableUsizeUsizeHashValueType::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableUsizeUsizeHashValueType::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeUsizeHashValueType::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeUsizeHashValueType::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrUsizeHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeUsize::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeUsize>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeUsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut HashNodeUsizeUsize>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeUsize::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeUsizeUsize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeUsize::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeUsizeUsize>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeUsize::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeUsize>;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeUsize::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeUsizeUsize>;
                // increment size
                let p = HashTableUsizeUsizeHashValueType::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueTypeHashNodePtrHashIterator_7::with_u1(
            __hash_iterator::<*mut HashNodeUsizeUsize>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureCallable {
    #[inline]
    pub unsafe fn call_callable(
        this: *const Self,
        __key: *const *mut Callable,
        __args2: *mut pair<*mut Callable, usize>,
    ) -> PairCallablePtrHashValueTypeHashNodePtrHashIterator {
        let hash: usize = (*HashTableUsizeCallable::hash_function((*this).this_)).call_x(*__key);
        let mut bc: usize = HashTableUsizeCallable::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeCallable>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                            && (*HashTableUsizeCallable::key_eq((*this).this_)).call_y(
                                *HashNodeUsizeCallable::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizeCallable>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCallable,
                    h = HashTableUsizeCallable::__construct_node_hash_usize::<pair<*mut Callable, usize>>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableUsizeCallable::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeCallable::max_load_factor((*this).this_)
                {
                    HashTableUsizeCallable::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableUsizeCallable::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeCallable::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeCallable::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCallable::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(UniquePtrCallable::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<*mut HashNodeUsizeCallable>);
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrCallable::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut HashNodeUsizeCallable>::__hash(
                                    (*(UniquePtrCallable::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeUsizeCallable>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(UniquePtrCallable::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeUsizeCallable>);
                    }
                } else {
                    (*(UniquePtrCallable::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrCallable::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>;
                }
                nd = UniquePtrCallable::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>;
                // increment size
                let p = HashTableUsizeCallable::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCallablePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeUsizeCallable>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringBasicStringString {
    #[inline]
    pub unsafe fn call_string_basic_string(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
    ) -> PairStringHashNodePtrHashIterator {
        let hash: usize = (*(HashTableI8CharTraits::hash_function((*this).this_) as *const __string_hash)).call(__key);
        let mut bc: usize = HashTableI8CharTraits::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI8CharTraits>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                            && (*HashTableI8CharTraits::key_eq((*this).this_)).call_string(
                                HashNodeI8CharTraits::__get_value(
                                    __hash_node_base::<*mut HashNodeI8CharTraits>::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashNode,
                    h = HashTableI8CharTraits::__construct_node_hash_usize_3::<*const basic_string<i8>>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableI8CharTraits::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI8CharTraits::max_load_factor((*this).this_)
                {
                    HashTableI8CharTraits::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableI8CharTraits::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI8CharTraits::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI8CharTraits::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI8CharTraits>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8CharTraits>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI8CharTraits>::__ptr(UniquePtrStringHashNode::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<*mut HashNodeI8CharTraits>);
                    // fix up __bucket_list_
                    *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8CharTraits>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(
                                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI8CharTraits>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI8CharTraits>::__ptr(UniquePtrStringHashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut HashNodeI8CharTraits>);
                    }
                } else {
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8CharTraits>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrStringHashNode::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI8CharTraits>;
                }
                nd = UniquePtrStringHashNode::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI8CharTraits>;
                // increment size
                let p = HashTableI8CharTraits::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeI8CharTraits>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureBlockPtrBlock {
    #[inline]
    pub unsafe fn call_block_ptr(
        this: *const Self,
        __key: *const *mut Block,
        __args2: *const *mut Block,
    ) -> pair<HashIteratorBlock, bool> {
        let hash: usize = (*HashTableBlockBlock::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = HashTableBlockBlock::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseBlock>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseBlock::__hash(nd) == hash
                            || __constrain_hash(HashNodeBaseBlock::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseBlock::__hash(nd) == hash
                            && (*HashTableBlockBlock::key_eq((*this).this_)).call_ptr(
                                *__hash_node::<*mut Block, *mut Block>::__get_value(HashNodeBaseBlock::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBlockPtrHashNode,
                    h = HashTableBlockBlock::__construct_node_hash_usize::<*const *mut Block>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableBlockBlock::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBlockBlock::max_load_factor((*this).this_)
                {
                    HashTableBlockBlock::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableBlockBlock::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBlockBlock::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBlockBlock::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseBlock::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrBlockPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseBlock)).__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseBlock::__ptr(
                        UniquePtrBlockPtrHashNode::get(&raw const h) as *mut HashNodeBaseBlock
                    );
                    // fix up __bucket_list_
                    *UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrBlockPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseBlock)).__next.is_null() {
                        *UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                HashNodeBaseBlock::__hash(
                                    (*(UniquePtrBlockPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseBlock))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseBlock::__ptr(
                            UniquePtrBlockPtrHashNode::get(&raw const h) as *mut HashNodeBaseBlock
                        );
                    }
                } else {
                    (*(UniquePtrBlockPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseBlock)).__next = (*pn).__next;
                    (*pn).__next = UniquePtrBlockPtrHashNode::get(&raw const h) as *mut HashNodeBaseBlock;
                }
                nd = UniquePtrBlockPtrHashNode::release(&raw mut h) as *mut HashNodeBaseBlock;
                // increment size
                let p = HashTableBlockBlock::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorBlock::with_node(nd), inserted)
    }
}

impl HashTableSourcePosition {
    #[inline]
    pub unsafe fn __deallocate_node_field(this: *mut Self, __nd: *mut HashNodeSourcePosition) {
        let alloc_: *mut allocator<HashNodeSourcePosition> = Self::__node_alloc(this);
        allocator_traits::<allocator<HashNodeSourcePosition>>::destroy_pair_2::<*const Field, SourcePosition>(
            *alloc_,
            HashNodeSourcePosition::__get_value(__nd),
        );
        __destroy_at::<HashNodeSourcePosition, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeSourcePosition>>::deallocate_allocator_ref(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_field(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeSourcePosition>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_field(this, __hash_node_base::<*mut HashNodeSourcePosition>::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_source_position(this: *mut Self) {
        Self::__deallocate_node_list_field(this, (*this).__first_node.__next);
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField::destroy(&raw mut (*this).__bucket_list);
    }
}

impl HashTableDeclarable {
    #[inline]
    pub unsafe fn __deallocate_node_string___hash_value_type(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>,
    ) {
        let alloc_: *mut AllocatorStringHashValueTypeHashNodeDeclarable = Self::__node_alloc(this);
        allocator_traits::<AllocatorStringHashValueTypeHashNodeDeclarable>::destroy_string_pair::<*mut Declarable>(
            *alloc_,
            __hash_node::<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>::__get_value(__nd),
        );
        __destroy_at::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>, (), (), 0>(__nd);
        allocator_traits::<AllocatorStringHashValueTypeHashNodeDeclarable>::deallocate_allocator_ref(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_string___hash_value_type(
        this: *mut Self,
        mut __np: *mut HashNodeBaseString_11,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_string___hash_value_type(this, HashNodeBaseString_11::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_declarable(this: *mut Self) {
        Self::__deallocate_node_list_string___hash_value_type(this, (*this).__first_node.__next);
        UniquePtrBasicString_11::destroy(&raw mut (*this).__bucket_list);
    }
}

impl rt::Destroy for HashTableClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableClassType) { HashTableClassType::destroy(this) }
}

impl rt::Destroy for HashTableMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableMacro) { HashTableMacro::destroy(this) }
}

impl rt::Destroy for HashTableInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableInstanceTypeTree) { HashTableInstanceTypeTree::destroy(this) }
}

impl rt::Destroy for HashTableUsizeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeDeclarable) { HashTableUsizeDeclarable::destroy(this) }
}

impl rt::Destroy for HashTableIdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableIdentifierExpression) { HashTableIdentifierExpression::destroy(this) }
}

impl rt::Destroy for HashTableSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableSourcePosition) { HashTableSourcePosition::destroy_source_position(this) }
}

impl rt::Destroy for HashTableUsizeField {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeField) { HashTableUsizeField::destroy(this) }
}

impl rt::Destroy for HashTableUsizeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeValue) { HashTableUsizeValue::destroy(this) }
}

impl rt::Destroy for HashTableBoolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBoolString) { HashTableBoolString::destroy_5(this) }
}

impl rt::Destroy for HashTableLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalLabel) { HashTableLocalLabel::destroy_5(this) }
}

impl rt::Destroy for HashTableLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalValue) { HashTableLocalValue::destroy_5(this) }
}

impl rt::Destroy for HashTableStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableStringBasicStringString) {
        HashTableStringBasicStringString::destroy_string(this)
    }
}

impl rt::Destroy for HashTableDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableDeclarable) { HashTableDeclarable::destroy_declarable(this) }
}

impl rt::Destroy for HashTableUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeString) { HashTableUsizeString::destroy_5(this) }
}

impl rt::Destroy for HashTableType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableType) { HashTableType::destroy_9(this) }
}

impl rt::Destroy for HashTableCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableCallable) { HashTableCallable::destroy_9(this) }
}

impl rt::Destroy for HashTableUsizeUsizeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeUsizeHashValueType) { HashTableUsizeUsizeHashValueType::destroy(this) }
}

impl rt::Destroy for HashTableUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeCallable) { HashTableUsizeCallable::destroy(this) }
}

impl rt::Destroy for HashTableI8CharTraits {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableI8CharTraits) { HashTableI8CharTraits::destroy_10(this) }
}

impl rt::Destroy for HashTableBlockBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBlockBlock) { HashTableBlockBlock::destroy(this) }
}

impl rt::Destroy for HashTableBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBuiltinPointerType) { HashTableBuiltinPointerType::destroy_10(this) }
}

impl rt::Destroy for HashTableUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUnionType) { HashTableUnionType::destroy_10(this) }
}

impl HashTableUsizeString {
    #[inline]
    pub unsafe fn with_hf(
        __hf: *const UnorderedMapHasherI8CharTraitsUsize,
        __eql: *const UnorderedMapEqualI8CharTraitsUsize,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrBasicString_13::with_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator::<allocator<*mut HashNodeBaseString_13>>::new(),
            ),
            __first_node: HashNodeBaseString_13::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: std::marker::PhantomData,
        }
    }
}

impl HashTableStringBasicStringString {
    pub unsafe fn find_const_string___hash_value_type(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> HashConstIteratorString_2 {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call_x_string_2(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrBasicString_8::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseString_8::__hash(nd)
                        || __constrain_hash(HashNodeBaseString_8::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString_8::__hash(nd) == hash && (*Self::key_eq_const(this)).call_y_string_2(__hash_node::<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst>::__get_value(HashNodeBaseString_8::__upcast(nd)), __k) {
                        return HashConstIteratorString_2::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_string___hash_value_type(
        this: *mut Self,
        __hash: usize,
        __args: *const PairStringBasicStringConstStringBasicStringConst,
    ) -> UniquePtrStringHashValueTypeHashNodeString {
        let na: *mut AllocatorStringHashValueTypeHashNodeString = Self::__node_alloc(this);
        let mut h: UniquePtrStringHashValueTypeHashNodeString = UniquePtrStringHashValueTypeHashNodeString::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeString>::allocate_allocator_ref_2(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeString>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___hash_value_type___hash_node_allocator_ref(
            UniquePtrStringHashValueTypeHashNodeString::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*UniquePtrStringHashValueTypeHashNodeString::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
