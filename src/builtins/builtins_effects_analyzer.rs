// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-effects-analyzer.cc, src/builtins/builtins-effects-analyzer.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator___hash_node_Builtin_void_ptr_ptr,
    op_ne___hash_const_iterator___hash_node_Builtin_void_ptr_ptr_ref,
};
use crate::src::copies::lib::array::array_BuiltinEffects_2537;
use crate::src::copies::lib::unordered_set::unordered_set_Builtin;
use crate::src::execution::isolate::Isolate;

impl BuiltinsEffectsAnalyzer {
    // static
    pub unsafe fn Setup(isolate: *mut Isolate) -> *mut Self {
        let analyzer: *mut Self = rt::operator_new(size_of::<Self>()) as *mut Self;
        *analyzer = rt::zeroed!(Self);
        Self::ctor(analyzer);
        Isolate::set_builtins_effects_analyzer(isolate, analyzer);
        analyzer
    }

    // static
    pub unsafe fn TearDown(isolate: *mut Isolate) {
        let analyzer = Isolate::builtins_effects_analyzer(isolate);
        Isolate::set_builtins_effects_analyzer(isolate, std::ptr::null_mut::<Self>());
        if !analyzer.is_null() {
            Self::dtor(analyzer);
            rt::operator_delete(analyzer as *mut rt::c_void);
        }
    }

    pub unsafe fn RegisterInitialEffects(
        this: *mut Self,
        builtin: Builtin,
        effects: BuiltinAllocateEffect,
        callees: *mut unordered_set_Builtin,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let builtin_id = builtin as usize;
        {
            rt::temp!(t_1, BuiltinEffects);
            let v_2 = t_1.p();
            (*v_2).can_allocate = effects;
            unordered_set_Builtin::ctor(&raw mut (*v_2).callees, callees);
            (*v_2).is_finalized = false;
            let a_3 = t_1.live();
            BuiltinEffects::op_assign(
                array_BuiltinEffects_2537::op_index(&raw mut (*this).builtins_effects_, builtin_id),
                a_3,
            )
        };
    }
}

pub unsafe fn FinalizeBuiltin(builtin: Builtin, builtins_effects: *mut array_BuiltinEffects_2537) {
    let effects: *mut BuiltinEffects = array_BuiltinEffects_2537::op_index(builtins_effects, builtin as usize);
    if (*effects).is_finalized {
        return;
    }
    if (*effects).can_allocate == builtin_allocate_effect::kUninitialized {
        // This builtin wasn't compiled with Turbofan; we assume that it can
        // allocate.
        // TODO(dmercadier): for CPP builtins, we could have a mechanism similar as
        // Runtime functions: annotate them with can_allocate/cant_allocate and
        // enforce this with a DisallowGarbageCollection scope.
        (*effects).can_allocate = builtin_allocate_effect::kYes;
        (*effects).is_finalized = true;
        return;
    }
    if (*effects).can_allocate != builtin_allocate_effect::kMaybeWithBuiltinCall {
        (*effects).is_finalized = true;
        return;
    }
    let mut begin_1 = unordered_set_Builtin::begin(&raw mut (*effects).callees);
    let end_1 = unordered_set_Builtin::end(&raw mut (*effects).callees);
    while op_ne___hash_const_iterator___hash_node_Builtin_void_ptr_ptr_ref(begin_1, end_1) {
        let callee = *begin_1.op_deref();
        let callee_effects: *mut BuiltinEffects =
            array_BuiltinEffects_2537::op_index(builtins_effects, callee as usize);
        if !(*callee_effects).is_finalized {
            // Note that we rely on builtins not recursviely calling each others. So
            // far, this always hold. If it ever stops holding, then we'll have
            // unbounded recursion here, and we can then think about fixing it.
            FinalizeBuiltin(callee, builtins_effects);
        }
        if (*callee_effects).can_allocate == builtin_allocate_effect::kYes {
            (*effects).can_allocate = builtin_allocate_effect::kYes;
            (*effects).is_finalized = true;
            return;
        }
        __hash_const_iterator___hash_node_Builtin_void_ptr_ptr::op_inc(&raw mut begin_1);
    }
    // None of the callees can allocate.
    (*effects).can_allocate = builtin_allocate_effect::kNo;
    (*effects).is_finalized = true;
}

impl BuiltinsEffectsAnalyzer {
    pub unsafe fn Finalize(this: *mut Self) {
        rt::check!(!(*this).is_finalized_, V8_Fatal, c"!is_finalized_");
        let mut i: usize = 0;
        while i < array_BuiltinEffects_2537::size(&raw const (*this).builtins_effects_) {
            FinalizeBuiltin(i as Builtin, &raw mut (*this).builtins_effects_);
            rt::check!(
                (*array_BuiltinEffects_2537::op_index(&raw mut (*this).builtins_effects_, i)).is_finalized,
                V8_Fatal,
                c"builtins_effects_[i].is_finalized"
            );
            i = i.wrapping_add(1);
        }
        (*this).is_finalized_ = true;
    }

    // This file is automatically generated by `tools/dev/gen-builtins-effects.py`.
    // Do not edit manually.
    pub unsafe fn Write(this: *mut Self, file: *const i8) {
        rt::check!((*this).is_finalized_, V8_Fatal, c"is_finalized_");
        rt::check!(!file.is_null(), V8_Fatal, c"(file) != nullptr");
        rt::large!(out, ofstream);
        ofstream::ctor_i8_ptr(out, file, ios_base::out);
        let _out = rt::guard(out);
        if string_view::ends_with(&string_view::__Cr_new_i8_ptr_1bb49(file), c".rs".as_ptr()) {
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsAnalyzer::Write). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"pub unsafe fn BuiltinCanAllocate(builtin: i32) -> bool { CAN_ALLOCATE[builtin as usize] }\n".as_ptr()), c"\n".as_ptr()), c"static CAN_ALLOCATE: [bool; ".as_ptr()), array_BuiltinEffects_2537::size(&raw const (*this).builtins_effects_)), c"] = [\n".as_ptr());
            let mut id: usize = 0;
            while id < array_BuiltinEffects_2537::size(&raw const (*this).builtins_effects_) {
                let mut effects: *const BuiltinEffects =
                    array_BuiltinEffects_2537::op_index(&raw mut (*this).builtins_effects_, id);
                rt::check!((*effects).is_finalized, V8_Fatal, c"effects.is_finalized");
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            out as *mut ostream,
                            if (*effects).can_allocate == builtin_allocate_effect::kYes {
                                c"    true,  // ".as_ptr() as *const [i8; 15]
                            } else {
                                c"    false, // ".as_ptr() as *const [i8; 15]
                            } as *const i8,
                        ),
                        Builtins::name(id as Builtin),
                    ),
                    c"\n".as_ptr(),
                );
                id = id.wrapping_add(1);
            }
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"];\n".as_ptr());
            return;
        }
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsState::write in builtins.cc). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"#include \"src/builtins/builtins.h\"\n".as_ptr()), c"\n".as_ptr()), c"namespace v8::internal {\n".as_ptr()), c"\n".as_ptr()), c"bool BuiltinCanAllocate(Builtin builtin) {\n".as_ptr()), c"  switch (builtin) {\n".as_ptr());
        let mut id: usize = 0;
        while id < array_BuiltinEffects_2537::size(&raw const (*this).builtins_effects_) {
            {
                let mut effects = rt::room!(BuiltinEffects);
                BuiltinEffects::ctor(
                    &raw mut effects,
                    array_BuiltinEffects_2537::op_index(&raw mut (*this).builtins_effects_, id),
                );
                let _effects = rt::guard(&raw mut effects);
                rt::check!(effects.is_finalized, V8_Fatal, c"effects.is_finalized");
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"    case Builtin::k".as_ptr()),
                        Builtins::name(id as Builtin),
                    ),
                    c":\n".as_ptr(),
                );
                match effects.can_allocate {
                    builtin_allocate_effect::kNo => {
                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"      return false;\n".as_ptr());
                    }
                    builtin_allocate_effect::kYes => {
                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"      return true;\n".as_ptr());
                    }
                    builtin_allocate_effect::kMaybeWithBuiltinCall | builtin_allocate_effect::kUninitialized => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            id = id.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    out as *mut ostream,
                                    c"    case Builtin::kNoBuiltinId:\n".as_ptr(),
                                ),
                                c"      UNREACHABLE();\n".as_ptr(),
                            ),
                            c"  }\n".as_ptr(),
                        ),
                        c"  UNREACHABLE();\n".as_ptr(),
                    ),
                    c"}\n".as_ptr(),
                ),
                c"\n".as_ptr(),
            ),
            c"}  // namespace v8::internal\n".as_ptr(),
        );
        ofstream::close(out);
    }
}

pub type BuiltinAllocateEffect = i32;
pub mod builtin_allocate_effect {
    pub const kUninitialized: i32 = 0;
    pub const kNo: i32 = 1;
    pub const kYes: i32 = 2;
    pub const kMaybeWithBuiltinCall: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinEffects {
    pub can_allocate: BuiltinAllocateEffect,
    pub callees: unordered_set_Builtin,
    pub is_finalized: bool,
}

impl rt::Destroy for BuiltinEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinEffects) { BuiltinEffects::dtor(this) }
}

impl BuiltinEffects {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            can_allocate: builtin_allocate_effect::kUninitialized,
            callees: unordered_set_Builtin::new(),
            is_finalized: false,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).can_allocate = (*p1).can_allocate;
        unordered_set_Builtin::ctor(&raw mut (*this).callees, &raw const (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).can_allocate = (*p1).can_allocate;
        unordered_set_Builtin::op_assign(&raw mut (*this).callees, &raw mut (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_set_Builtin::dtor(&raw mut (*this).callees); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsEffectsAnalyzer {
    pub builtins_effects_: array_BuiltinEffects_2537,
    pub is_finalized_: bool,
    // Since builtins can be generated in parallel, updating {builtins_effects_}
    // is protected by a mutex.
    pub mutex_: Mutex,
}

impl BuiltinsEffectsAnalyzer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        array_BuiltinEffects_2537::ctor(&raw mut (*this).builtins_effects_);
        (*this).is_finalized_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        array_BuiltinEffects_2537::dtor(&raw mut (*this).builtins_effects_);
    }
}
