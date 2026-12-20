// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-function-inl.h, src/objects/js-function.cc, src/objects/js-function.h
// What libv8.so has in another form than src/objects/js_function.rs, or alone.

use super::*;

impl JSFunction {
    pub unsafe fn trace_optimization_status(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        if !V8_FLAGS.trace_opt_status.to_value() {
            return;
        }
        let isolate = Isolate::Current();
        printf(c"[optimization status (".as_ptr(), rt::va!());
        {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
            OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
        }
        printf(c")".as_ptr(), rt::va!());
        if rt::strlen(rt::scoped(Self::debug_name_c_str(this)).0.get()) == 0 {
            printf(
                c" (anonymous %p)".as_ptr(),
                rt::va!(HeapObject::ptr(&raw const (*this).base.base.base.base) as *mut rt::c_void),
            );
        } else {
            printf(c" %s".as_ptr(), rt::va!(rt::scoped(Self::debug_name_c_str(this)).0.get()));
        }
        if !Self::has_feedback_vector(this) {
            printf(c" !feedback]\n".as_ptr(), rt::va!());
            return;
        }
        printf(
            c" %s".as_ptr(),
            rt::va!(code_kind_to_string(*optional::value_move(&mut Self::get_active_tier(
                this,
                IsolateForSandbox::new(isolate)
            )))),
        );
        if Self::is_maglev_requested(this, isolate) {
            printf(c" ^M".as_ptr(), rt::va!());
        } else if Self::is_turbofan_requested(this, isolate) {
            printf(c" ^TF".as_ptr(), rt::va!());
        }
        let feedback = Self::feedback_vector(this);
        let metadata = FeedbackVector::metadata(feedback.arrow());
        let mut i: i32 = 0;
        while i < FeedbackMetadata::slot_count(metadata.arrow()) {
            let slot = FeedbackSlot::with_id(i);
            if matches!(FeedbackMetadata::get_kind(metadata.arrow(), slot), FeedbackSlotKind::JumpLoop) {
                let value = FeedbackVector::get(feedback.arrow(), slot);
                if value.base.is_cleared_weak() {
                    printf(c" .".as_ptr(), rt::va!());
                } else {
                    let code = CodeWrapper::code(
                        cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(
                            value.base.get_heap_object_assume_weak_weak(),
                        )
                        .arrow(),
                        IsolateForSandbox::new(isolate),
                    );
                    printf(c" %i:".as_ptr(), rt::va!(Code::osr_offset(code.arrow()).to_int()));
                    if matches!(Code::kind(code.arrow()), CodeKind::MAGLEV) {
                        printf(c"m".as_ptr(), rt::va!());
                    } else {
                        printf(c"t".as_ptr(), rt::va!());
                    }
                }
            }
            i += 1;
        }
        printf(c"]\n".as_ptr(), rt::va!());
    }
}
