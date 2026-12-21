// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-function-inl.h, src/objects/js-function.cc, src/objects/js-function.h
// What libv8.so has in another form than src/objects/js_function.rs, or alone.

use super::*;

impl JSFunction {
    pub unsafe fn trace_optimization_status(&self, format: Ptr<i8>, va_: rt::Varargs) {
        if !V8_FLAGS.trace_opt_status.to_value() {
            return;
        }
        let isolate = Isolate::Current();
        printf(c"[optimization status (".p(), rt::va!());
        {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
            OS::v_print(format, arguments.p().cast());
        }
        printf(c")".p(), rt::va!());
        if rt::strlen(rt::scoped(self.debug_name_c_str()).0.get()) == 0 {
            printf(c" (anonymous %p)".p(), rt::va!(Ptr::new(self.ptr() as *mut rt::c_void)));
        } else {
            printf(c" %s".p(), rt::va!(rt::scoped(self.debug_name_c_str()).0.get()));
        }
        if !self.has_feedback_vector() {
            printf(c" !feedback]\n".p(), rt::va!());
            return;
        }
        printf(
            c" %s".p(),
            rt::va!(code_kind_to_string(
                *Ptr::to(&mut self.get_active_tier(IsolateForSandbox::from_isolate(isolate))).value_move()
            )),
        );
        if self.is_maglev_requested(isolate) {
            printf(c" ^M".p(), rt::va!());
        } else if self.is_turbofan_requested(isolate) {
            printf(c" ^TF".p(), rt::va!());
        }
        let feedback = self.feedback_vector();
        let metadata = feedback.metadata();
        let mut i: i32 = 0;
        while i < metadata.slot_count() {
            let slot = FeedbackSlot::with_id(i);
            if matches!(metadata.get_kind(slot), FeedbackSlotKind::JumpLoop) {
                let value = feedback.get(slot);
                if value.is_cleared_weak() {
                    printf(c" .".p(), rt::va!());
                } else {
                    let code = cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(
                        value.get_heap_object_assume_weak_weak(),
                    )
                    .code(IsolateForSandbox::from_isolate(isolate));
                    printf(c" %i:".p(), rt::va!(code.osr_offset().to_int()));
                    if matches!(code.kind(), CodeKind::MAGLEV) {
                        printf(c"m".p(), rt::va!());
                    } else {
                        printf(c"t".p(), rt::va!());
                    }
                }
            }
            i += 1;
        }
        printf(c"]\n".p(), rt::va!());
    }
}
