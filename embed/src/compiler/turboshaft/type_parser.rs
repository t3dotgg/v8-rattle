// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h
// What libv8.so has in another form than src/compiler/turboshaft/type_parser.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;

impl TypeParser {
    #[inline]
    pub unsafe fn parse_set_elements<T: Copy>(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: ReadValue<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false> + SortDispatch,
        allocator<T>: Allocate<T>,
        __equal_to: CallWithValue<T, T, T, T>,
    {
        rt::scoped!(vector<T, allocator<T>>, elements = vector::<T, allocator<T>>::new());
        if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
            *ret.m() = optional::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_value(elements.p());
            return;
        }
        loop {
            let element_opt = <Self as ReadValue<T>>::read_value(self);
            if !element_opt.to_bool() {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
            elements.push_back_copy(*element_opt.deref_mut());
            if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
                break;
            }
            if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(elements.p());
        elements.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(elements.begin_mut(), elements.end_mut())),
            __wrap_iter::from_ptr(elements.end_mut()),
        );
        *ret.m() = optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value(elements.p());
    }
}
