// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h
// What libv8.so has in another form than src/compiler/turboshaft/type_parser.rs, or alone.

use super::*;
use crate::src::base::growing_circular_queue::Allocate;

impl TypeParser {
    #[inline]
    pub unsafe fn parse_set_elements<T: Copy>(
        ret: *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
        this: *mut Self,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: ReadValue<T>,
        allocator<T>: Allocate<T>,
        *mut T: SortDispatch,
        __equal_to: CallWithLhs<T, T, bool, T, T>,
    {
        rt::scoped!(vector<T, allocator<T>>, elements = vector::<T, allocator<T>>::new());
        if Self::is_next(this, &string_view::of(c"}")) {
            *ret = optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_value(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = <Self as ReadValue<T>>::read_value(this);
            if !element_opt.to_bool() {
                *ret = optional_2::from_nullopt_t(NULLOPT);
                return;
            }
            vector::<T, allocator<T>>::push_back_copy(&raw mut elements, *optional::deref_mut(&raw mut element_opt));
            if Self::is_next(this, &string_view::of(c"}")) {
                break;
            }
            if !Self::consume_if(this, &string_view::of(c",")) {
                *ret = optional_2::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(&raw mut elements);
        vector::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::from_ptr(unique(vector::begin_mut(&raw mut elements), vector::end_mut(&raw mut elements))),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut elements)),
        );
        *ret = optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value(&raw mut elements);
    }
}
