// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimizer.cc, src/deoptimizer/deoptimizer.h
// What libv8.so has in another form than src/deoptimizer/deoptimizer.rs, or alone.

use super::*;

impl FrameWriter {
    #[inline]
    pub unsafe fn push_translated_value(
        this: *mut Self,
        iterator: *const TranslatedFrameIterator,
        debug_hint: *const i8,
    ) -> TaggedObject {
        let _cmp = cmp_ge_impl_u32_2::<u32>((*this).top_offset, SYSTEM_POINTER_SIZE);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= kSystemPointerSize");
        (*this).top_offset = (*this).top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        Self::write_translated_value_at(this, (*this).top_offset, iterator, debug_hint)
    }

    #[inline]
    pub unsafe fn push_stack_js_arguments(
        this: *mut Self,
        iterator: *mut TranslatedFrameIterator,
        parameters_count: i32,
    ) {
        // Walk values forward (receiver first, argN last) and write each into its
        // destination slot. The layout matches a reverse-push: receiver lands at
        // the lowest offset and argN at the highest. This avoids buffering
        // iterators in a temporary vector.
        let _cmp = cmp_ge_impl_u32_2::<u32>((*this).top_offset, parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE));
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= parameters_count * kSystemPointerSize");
        let final_top_offset =
            (*this).top_offset.wrapping_sub(parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
        let mut i: i32 = 0;
        while i < parameters_count {
            let slot_offset = final_top_offset.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
            Self::write_translated_value_at(this, slot_offset, iterator, c"stack parameter".as_ptr());
            i += 1;
            TranslatedFrameIterator::inc(iterator);
        }
        (*this).top_offset = final_top_offset;
    }

    #[inline]
    pub unsafe fn push_value(this: *mut Self, value: isize) {
        let _cmp = cmp_ge_impl_u32_2::<u32>((*this).top_offset, 0);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= 0");
        (*this).top_offset = (*this).top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        FrameDescription::set_frame_slot((*this).frame, (*this).top_offset, value);
    }
}
