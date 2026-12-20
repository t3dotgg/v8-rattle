// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-effects-analyzer.cc, src/builtins/builtins-effects-analyzer.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator___hash_node_i32_void_ptr_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::execution::isolate::Isolate;

impl BuiltinsEffectsAnalyzer {
    // static
    pub unsafe fn Setup(isolate: *mut Isolate) -> *mut Self {
        let analyzer = rt::operator_new(size_of::<Self>()) as *mut Self;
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
        callees: *mut unordered_set_i32,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let builtin_id = builtin as usize;
        {
            rt::temp!(t_1, BuiltinEffects);
            BuiltinEffects::op_assign((&raw mut (*this).builtins_effects_ as *mut BuiltinEffects).add(builtin_id), {
                let v_2 = t_1.p();
                (*v_2).can_allocate = effects;
                unordered_set_i32::ctor_unordered_set_Builtin_ref(&raw mut (*v_2).callees, callees);
                (*v_2).is_finalized = false;
                t_1.live()
            });
        }
    }
}

pub unsafe fn FinalizeBuiltin(builtin: Builtin, builtins_effects: *mut BuiltinEffects) {
    let effects = builtins_effects.add(builtin as usize);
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
    let mut begin_1 = unordered_set_i32::__Cr_begin_aca29(&raw mut (*effects).callees);
    let end_1 = unordered_set_i32::__Cr_end_58833(&raw mut (*effects).callees);
    while __Cr_op_ne_T_T_abc4b::<Builtin, Builtin>(begin_1, end_1) {
        let callee = *begin_1.op_deref();
        let callee_effects = builtins_effects.add(callee as usize);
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
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::op_inc(&raw mut begin_1);
    }
    // None of the callees can allocate.
    (*effects).can_allocate = builtin_allocate_effect::kNo;
    (*effects).is_finalized = true;
}

impl BuiltinsEffectsAnalyzer {
    pub unsafe fn Finalize(this: *mut Self) {
        rt::check!(!(*this).is_finalized_, V8_Fatal, c"!is_finalized_");
        for i in 0..crate::builtin_definitions::COUNT as usize {
            FinalizeBuiltin(i as Builtin, &raw mut (*this).builtins_effects_ as *mut BuiltinEffects);
            rt::check!(
                (*(&raw mut (*this).builtins_effects_ as *mut BuiltinEffects).add(i)).is_finalized,
                V8_Fatal,
                c"builtins_effects_[i].is_finalized"
            );
        }
        (*this).is_finalized_ = true;
    }

    // This file is automatically generated by `tools/dev/gen-builtins-effects.py`.
    // Do not edit manually.
    pub unsafe fn Write(this: *mut Self, file: *const i8) {
        rt::check!((*this).is_finalized_, V8_Fatal, c"is_finalized_");
        rt::check!(!file.is_null(), V8_Fatal, c"(file) != nullptr");
        rt::local!(out, ofstream);
        ofstream::ctor_i8_ptr(out, file, ios_base::out);
        let _out = rt::guard(out);
        if basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(file).ends_with(c".rs".as_ptr()) {
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsAnalyzer::Write). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"pub unsafe fn BuiltinCanAllocate(builtin: i32) -> bool { CAN_ALLOCATE[builtin as usize] }\n".as_ptr()), c"\n".as_ptr()), c"static CAN_ALLOCATE: [bool; ".as_ptr()), crate::builtin_definitions::COUNT), c"] = [\n".as_ptr());
            for id in 0..crate::builtin_definitions::COUNT as usize {
                let effects =
                    (&raw mut (*this).builtins_effects_ as *mut BuiltinEffects).add(id) as *const BuiltinEffects;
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
            }
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"];\n".as_ptr());
            return;
        }
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsState::write in builtins.cc). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"#include \"src/builtins/builtins.h\"\n".as_ptr()), c"\n".as_ptr()), c"namespace v8::internal {\n".as_ptr()), c"\n".as_ptr()), c"bool BuiltinCanAllocate(Builtin builtin) {\n".as_ptr()), c"  switch (builtin) {\n".as_ptr());
        for id in 0..crate::builtin_definitions::COUNT as usize {
            rt::local!(effects, BuiltinEffects);
            BuiltinEffects::ctor(effects, (&raw mut (*this).builtins_effects_ as *mut BuiltinEffects).add(id));
            let _effects = rt::guard(effects);
            rt::check!((*effects).is_finalized, V8_Fatal, c"effects.is_finalized");
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"    case Builtin::k".as_ptr()),
                    Builtins::name(id as Builtin),
                ),
                c":\n".as_ptr(),
            );
            match (*effects).can_allocate {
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
    pub callees: unordered_set_i32,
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
            callees: unordered_set_i32::new(),
            is_finalized: false,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).can_allocate = (*p1).can_allocate;
        unordered_set_i32::ctor_unordered_set_Builtin_ref(&raw mut (*this).callees, &raw const (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).can_allocate = (*p1).can_allocate;
        unordered_set_i32::op_assign_unordered_set_Builtin_ref(&raw mut (*this).callees, &raw mut (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_set_i32::__Cr_dtor_eee2f(&raw mut (*this).callees); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsEffectsAnalyzer {
    pub builtins_effects_: [BuiltinEffects; crate::builtin_definitions::COUNT as usize],
    pub is_finalized_: bool,
    // Since builtins can be generated in parallel, updating {builtins_effects_}
    // is protected by a mutex.
    pub mutex_: Mutex,
}

impl BuiltinsEffectsAnalyzer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).builtins_effects_ as *mut BuiltinEffects, 2537usize, |e_1| {
            *e_1 = BuiltinEffects::new()
        });
        (*this).is_finalized_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        rt::destroy_array(&raw mut (*this).builtins_effects_ as *mut BuiltinEffects, 2537usize);
    }
}
