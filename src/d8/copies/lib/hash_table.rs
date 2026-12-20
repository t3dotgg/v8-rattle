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

use crate::imports::{__libcpp_verbose_abort, __next_prime};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::memory;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    BucketListDeallocatorWorker, HashConstIteratorModule, HashIteratorModuleGlobalHashValueTypeHashNodePtr,
    HashNodeBaseModuleGlobalHashValueTypeHashNodePtr, HashNodeBaseString_14, HashNodeBaseString_3, HashNodeWorker,
    HashTableCounter, HashTableEmplaceUniqueClosureModuleGlobalHashValueType,
    HashTableEmplaceUniqueClosureModuleGlobalHashValueType_2, HashTableF64, HashTableWorker, __bucket_list_deallocator,
    __constrain_hash_2, __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2_2, __next_hash_pow2_2,
    eq, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorModule, AllocatorStringHashValueTypeHashNodeF64, HashSharedPtr, UniquePtrBasicString_14, UniquePtrGlobal,
    UniquePtrModuleGlobalHashValueTypeHashNode, UniquePtrStringHashValueTypeHashNodeF64,
    UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray, __destroy_at, allocator, allocator_traits, shared_ptr,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::unordered_map::UnorderedMapEqualModuleGlobalConst;
use crate::lib::utility::{
    PairModuleGlobalConst, PairStringBasicStringConstF64, __try_key_extraction, pair, piecewise_construct_t, swap_ref,
    swap_ref_4, swap_ref_5,
};
use crate::opaque::{HashValueTypeF64, HashValueTypeStringModule};
use crate::src::d8::copies::lib::memory::{
    __construct_at_module, __construct_at_string___hash_value_type___hash_node_allocator_ref,
};
use crate::src::d8::copies::lib::unordered_map::UnorderedMapHasherModuleGlobalConst;
use crate::src::d8::d8::Worker;

impl __hash_node<HashValueTypeF64, PairStringBasicStringConstF64> {
    #[inline]
    pub unsafe fn construct_f64(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeF64,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseString_3) =
            HashNodeBaseString_3::with_next(std::ptr::null_mut::<HashNodeBaseString_3>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeF64>::construct_string___hash_value_type___hash_node_allocator(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableStringBasicStringModule {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrGlobal,
    pub __first_node: HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
    pub __size: usize,
    pub __hasher: UnorderedMapHasherModuleGlobalConst,
    pub __max_load_factor: f32,
}

impl HashTableStringBasicStringModule {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut UnorderedMapHasherModuleGlobalConst {
        &raw mut (*this).__hasher
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut UnorderedMapEqualModuleGlobalConst {
        &raw mut (*this).__bucket_list as *mut UnorderedMapEqualModuleGlobalConst
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut AllocatorModule {
        &raw mut (*this).__bucket_list as *mut AllocatorModule
    }

    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut PairModuleGlobalConst,
    ) -> pair<HashIteratorModuleGlobalHashValueTypeHashNodePtr, bool> {
        __try_key_extraction::<
            HashTableEmplaceUniqueClosureModuleGlobalHashValueType,
            HashTableEmplaceUniqueClosureModuleGlobalHashValueType_2,
            *mut PairModuleGlobalConst,
            HashIteratorModuleGlobalHashValueTypeHashNodePtr,
            Global<Module>,
            PairModuleGlobalConst,
            (),
            (),
            (),
        >(
            HashTableEmplaceUniqueClosureModuleGlobalHashValueType { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureModuleGlobalHashValueType_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator::<allocator<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>>::size_const(
            UniquePtrGlobal::get_deleter_const(&raw const (*this).__bucket_list),
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeStringModule, PairModuleGlobalConst>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<AllocatorModule>::destroy_pair_5::<Global<Module>, basic_string<i8>>(
            *alloc_,
            __hash_node::<HashValueTypeStringModule, PairModuleGlobalConst>::__get_value(__nd),
        );
        __destroy_at::<__hash_node<HashValueTypeStringModule, PairModuleGlobalConst>, (), (), 0>(__nd);
        allocator_traits::<AllocatorModule>::deallocate::<__hash_node<HashValueTypeStringModule, PairModuleGlobalConst>>(
            alloc_, __nd, 1,
        );
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node(this, HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new(
        __hf: *const UnorderedMapHasherModuleGlobalConst,
        __eql: *const UnorderedMapEqualModuleGlobalConst,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrGlobal::with_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator::<allocator<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>>::new(
                ),
            ),
            __first_node: HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::new(),
            __size: 0,
            __hasher: *__hf,
            __max_load_factor: 1.0,
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node.__next);
        UniquePtrGlobal::destroy_2(&raw mut (*this).__bucket_list);
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> HashIteratorModuleGlobalHashValueTypeHashNodePtr {
        HashIteratorModuleGlobalHashValueTypeHashNodePtr::with_node(std::ptr::null_mut::<
            HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
        >())
    }

    pub unsafe fn __rehash(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash(this, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(*Self::size(this) as f32 / *Self::max_load_factor(this))))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*Self::size(this) as f32 / *Self::max_load_factor(this))))
            });
            if __n < bc {
                Self::__do_rehash(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc =
            __bucket_list_deallocator::<allocator<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>>::__alloc(
                UniquePtrGlobal::get_deleter(&raw mut (*this).__bucket_list),
            );
        UniquePtrGlobal::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::<allocator<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>>::allocate::<
                    *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
                >(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>()
            },
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>>::size(
            UniquePtrGlobal::get_deleter(&raw mut (*this).__bucket_list),
        ) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrGlobal::index(&raw const (*this).__bucket_list, __i) =
                std::ptr::null_mut::<HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>();
        }
        let mut pp = HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(cp), __bucket_count);
        *UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash)).is_null() {
                *UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn find(
        this: *mut Self,
        __k: *const Global<Module>,
    ) -> HashIteratorModuleGlobalHashValueTypeHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd), bc)
                            == chash)
                {
                    if HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_module_global(
                            __hash_node::<HashValueTypeStringModule, PairModuleGlobalConst>::__get_value(
                                HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return HashIteratorModuleGlobalHashValueTypeHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut PairModuleGlobalConst,
    ) -> UniquePtrModuleGlobalHashValueTypeHashNode {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrModuleGlobalHashValueTypeHashNode::with_p_move(
            allocator_traits::<AllocatorModule>::allocate::<
                __hash_node<HashValueTypeStringModule, PairModuleGlobalConst>,
            >(na, 1),
            __hash_node_destructor::<AllocatorModule>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_module(
            UniquePtrModuleGlobalHashValueTypeHashNode::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*UniquePtrModuleGlobalHashValueTypeHashNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: HashConstIteratorModule,
    ) -> HashIteratorModuleGlobalHashValueTypeHashNodePtr {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator::<HashValueTypeStringModule, PairModuleGlobalConst>(__p, HashConstIteratorModule::from___hash_node(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = HashIteratorModuleGlobalHashValueTypeHashNodePtr::with_node(np);
        HashIteratorModuleGlobalHashValueTypeHashNodePtr::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut UniquePtrModuleGlobalHashValueTypeHashNode;
        r
    }

    pub unsafe fn __erase_unique(this: *mut Self, __k: *const Global<Module>) -> usize {
        let i = Self::find(this, __k);
        if eq::<HashValueTypeStringModule, PairModuleGlobalConst>(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, HashConstIteratorModule::from___hash_node(i));
        1
    }

    pub unsafe fn remove(this: *mut Self, __p: HashConstIteratorModule) -> UniquePtrModuleGlobalHashValueTypeHashNode {
        // current node
        let cn = __p.__node;
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(cn), bc);
        // find previous node
        let mut pn = *UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash);
        while (*pn).__next != cn {
            pn = (*pn).__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__ptr(&raw mut (*this).__first_node)
            || __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(pn), bc) != chash
        {
            if (*cn).__next.is_null()
                || __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash((*cn).__next), bc)
                    != chash
            {
                *UniquePtrGlobal::index(&raw const (*this).__bucket_list, chash) =
                    std::ptr::null_mut::<HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next.is_null() {
            let nhash = __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash((*cn).__next), bc);
            if nhash != chash {
                *UniquePtrGlobal::index(&raw const (*this).__bucket_list, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next = (*cn).__next;
        (*cn).__next = std::ptr::null_mut::<HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>();
        let p = Self::size(this);
        *p = (*p).wrapping_sub(1);
        UniquePtrModuleGlobalHashValueTypeHashNode::with_p_move(
            HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__upcast(cn),
            __hash_node_destructor::<AllocatorModule>::new(Self::__node_alloc(this), true),
        )
    }
}

impl HashTableEmplaceUniqueClosureModuleGlobalHashValueType {
    #[inline]
    pub unsafe fn call_module_global_hash_value_type(
        this: *const Self,
        __key: *const Global<Module>,
        __args2: *mut PairModuleGlobalConst,
    ) -> pair<HashIteratorModuleGlobalHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableStringBasicStringModule::hash_function((*this).this_)).call(__key);
        let mut bc = HashTableStringBasicStringModule::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseModuleGlobalHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrGlobal::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableStringBasicStringModule::key_eq((*this).this_)).call_y_module_global(
                                __hash_node::<HashValueTypeStringModule, PairModuleGlobalConst>::__get_value(
                                    HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__upcast(nd),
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
                    UniquePtrModuleGlobalHashValueTypeHashNode,
                    h = HashTableStringBasicStringModule::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableStringBasicStringModule::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringModule::max_load_factor((*this).this_)
                {
                    HashTableStringBasicStringModule::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringBasicStringModule::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringModule::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringModule::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrGlobal::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrModuleGlobalHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__ptr(
                        UniquePtrModuleGlobalHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrGlobal::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrModuleGlobalHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrGlobal::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__hash(
                                    (*(UniquePtrModuleGlobalHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseModuleGlobalHashValueTypeHashNodePtr::__ptr(
                            UniquePtrModuleGlobalHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*(UniquePtrModuleGlobalHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrModuleGlobalHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr;
                }
                nd = UniquePtrModuleGlobalHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseModuleGlobalHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableStringBasicStringModule::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorModuleGlobalHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableCounter {
    pub unsafe fn clear_string(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__deallocate_node_list_hash_value_type___hash_node_ptr___hash_node_base_ptr_2(
                this,
                (*this).__first_node.__next,
            );
            (*this).__first_node.__next = std::ptr::null_mut::<HashNodeBaseString_14>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrBasicString_14::index(&raw const (*this).__bucket_list, __i) =
                    std::ptr::null_mut::<HashNodeBaseString_14>();
            }
            *Self::size(this) = 0;
        }
    }
}

impl HashTableF64 {
    pub unsafe fn __construct_node_hash_string_move_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*mut basic_string<i8>>,
        __args_4: *mut tuple_5,
    ) -> UniquePtrStringHashValueTypeHashNodeF64 {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeF64::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeF64>::allocate::<
                __hash_node<HashValueTypeF64, PairStringBasicStringConstF64>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeF64>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___hash_value_type___hash_node_allocator_ref(
            UniquePtrStringHashValueTypeHashNodeF64::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*UniquePtrStringHashValueTypeHashNodeF64::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableWorker {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(memory::eq::<HashNodeWorker>(*Self::__node_alloc(this), *Self::__node_alloc(__u)), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::release(&raw mut (*this).__bucket_list);
        UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::release(&raw mut (*__u).__bucket_list),
        );
        UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::reset_with_ptr(&raw mut (*__u).__bucket_list, npp);
        swap_ref::<usize>(
            BucketListDeallocatorWorker::size(UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::get_deleter(
                &raw mut (*this).__bucket_list,
            )),
            BucketListDeallocatorWorker::size(UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::get_deleter(
                &raw mut (*__u).__bucket_list,
            )),
        );
        swap_ref::<*mut __hash_node_base<*mut HashNodeWorker>>(
            &raw mut (*this).__first_node.__next,
            &raw mut (*__u).__first_node.__next,
        );
        swap_ref::<usize>(&raw mut (*this).__size, &raw mut (*__u).__size);
        swap_ref_4::<HashSharedPtr<shared_ptr<Worker>>>(
            &raw mut (*this).__bucket_list as *mut HashSharedPtr<shared_ptr<Worker>>,
            &raw mut (*__u).__bucket_list as *mut HashSharedPtr<shared_ptr<Worker>>,
        );
        swap_ref::<f32>(&raw mut (*this).__max_load_factor, &raw mut (*__u).__max_load_factor);
        swap_ref_5::<equal_to<shared_ptr<Worker>>>(
            &raw mut (*this).__bucket_list as *mut equal_to<shared_ptr<Worker>>,
            &raw mut (*__u).__bucket_list as *mut equal_to<shared_ptr<Worker>>,
        );
        if *Self::size(this) > 0 {
            *UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeWorker>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut HashNodeWorker>::__ptr(&raw mut (*this).__first_node);
        }
        if *Self::size(__u) > 0 {
            *UniquePtrWorkerSharedPtrHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*__u).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeWorker>::__hash((*__u).__first_node.__next),
                    Self::bucket_count(__u),
                ),
            ) = __hash_node_base::<*mut HashNodeWorker>::__ptr(&raw mut (*__u).__first_node);
        }
    }
}
