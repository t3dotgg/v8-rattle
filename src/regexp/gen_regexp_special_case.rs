// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/gen-regexp-special-case.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{
    add, cerr, char32At, closeOver, ctor_UnicodeString_ref_UErrorCode_ref, ctor_i32, exit, getRangeCount, getRangeEnd,
    getRangeStart, getRoot, icu_78_ctor_cbc22, icu_78_ctor_i8_ptr_e511e, removeAll, remove_i32, set, toUpper,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::fstream::ofstream;
use crate::lib::iomanip::{op_shl_char_traits_i8, op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_SUCCESS, U_ZERO_ERROR};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};

pub const kSurrogateStart: u32 = 0xd800;

pub const kSurrogateEnd: u32 = 0xdfff;

pub const kNonBmpStart: u32 = 0x10000;

/// This implements ECMAScript 2020 21.2.2.8.2 (Runtime Semantics:
/// Canonicalize) step 3, which is used to determine whether
/// characters match when ignoreCase is true and unicode is false.
pub unsafe fn Canonicalize(ch: i32) -> i32 {
    // a. Assert: ch is a UTF-16 code unit.
    let _cmp = CmpLEImpl_i32_i32(ch, 0xffff);
    rt::check!(_cmp, V8_Fatal, c"ch <= 0xffff");
    // b. Let s be the String value consisting of the single code unit ch.
    rt::local!(s, UnicodeString);
    ctor_i32(s, ch);
    let _s = rt::guard(s);
    // c. Let u be the same result produced as if by performing the algorithm
    // for String.prototype.toUpperCase using s as the this value.
    // d. Assert: Type(u) is String.
    let u = toUpper(s, getRoot());
    // e. If u does not consist of a single code unit, return ch.
    if UnicodeString::length(u) != 1 {
        return ch;
    }
    // f. Let cu be u's single code unit element.
    let cu = char32At(u, 0);
    // g. If the value of ch >= 128 and the value of cu < 128, return ch.
    if ch >= 128 && cu < 128 {
        return ch;
    }
    // h. Return cu.
    cu
}

/// Removes supplementary code points from |set| and returns whether any were
/// present. Since Unicode 18, the case closure of a BMP character can contain
/// supplementary code points (U+1DF95 LATIN SMALL LIGATURE LONG S WITH
/// DESCENDER S case-folds to U+00DF LATIN SMALL LETTER SHARP S). Non-unicode
/// ignoreCase matching compares UTF-16 code units, so a supplementary code
/// point never matches a BMP character and does not take part in Canonicalize.
pub unsafe fn RemoveSupplementary(set: *mut UnicodeSet) -> bool {
    let kFirstSupplementary = kNonBmpStart as i32;
    if UnicodeSet::containsSome(set, kFirstSupplementary, 0x10ffff) == 0 {
        return false;
    }
    remove_i32(set, kFirstSupplementary, 0x10ffff);
    true
}

/// The following code generates "src/regexp/special-case.cc".
pub unsafe fn PrintSet(out: *mut ofstream, name: *const i8, set: *const UnicodeSet) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"icu::UnicodeSet Build".as_ptr()),
                name,
            ),
            c"() {\n".as_ptr(),
        ),
        c"  icu::UnicodeSet set;\n".as_ptr(),
    );
    let mut i: i32 = 0;
    while i < getRangeCount(set) {
        if getRangeStart(set, i) == getRangeEnd(set, i) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"  set.add(0x".as_ptr()),
                    getRangeStart(set, i),
                ),
                c");\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"  set.add(0x".as_ptr()),
                            getRangeStart(set, i),
                        ),
                        c", 0x".as_ptr(),
                    ),
                    getRangeEnd(set, i),
                ),
                c");\n".as_ptr(),
            );
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"  set.freeze();\n".as_ptr()),
            c"  return set;\n".as_ptr(),
        ),
        c"}\n\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"struct ".as_ptr()),
                                        name,
                                    ),
                                    c"Data {\n".as_ptr(),
                                ),
                                c"  ".as_ptr(),
                            ),
                            name,
                        ),
                        c"Data() : set(Build".as_ptr(),
                    ),
                    name,
                ),
                c"()) {}\n".as_ptr(),
            ),
            c"  const icu::UnicodeSet set;\n".as_ptr(),
        ),
        c"};\n\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"//static\n".as_ptr()),
                                        c"const icu::UnicodeSet& CaseFolding::".as_ptr(),
                                    ),
                                    name,
                                ),
                                c"() {\n".as_ptr(),
                            ),
                            c"  static base::LazyInstance<".as_ptr(),
                        ),
                        name,
                    ),
                    c"Data>::type set =\n".as_ptr(),
                ),
                c"      LAZY_INSTANCE_INITIALIZER;\n".as_ptr(),
            ),
            c"  return set.Pointer()->set;\n".as_ptr(),
        ),
        c"}\n\n".as_ptr(),
    );
}

/// The same for Rust, as a table of ranges. port/src/regexp/special-case.rs
/// makes the set from it.
pub unsafe fn PrintRustSet(out: *mut ofstream, name: *const i8, set: *const UnicodeSet) {
    ostream::__Cr_op_shl_fn_912af(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"\npub static ".as_ptr()),
                            name,
                        ),
                        c": [(i32, i32); ".as_ptr(),
                    ),
                    Some(dec),
                ),
                getRangeCount(set),
            ),
            c"] = [\n".as_ptr(),
        ),
        Some(hex),
    );
    let mut i: i32 = 0;
    while i < getRangeCount(set) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"    (0x".as_ptr()),
                        getRangeStart(set, i),
                    ),
                    c", 0x".as_ptr(),
                ),
                getRangeEnd(set, i),
            ),
            c"),\n".as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"];\n".as_ptr());
}

pub unsafe fn PrintSpecial(out: *mut ofstream, is_rust: bool) {
    rt::local!(current, UnicodeSet);
    icu_78_ctor_cbc22(current);
    let _current = rt::guard(current);
    rt::local!(special_add, UnicodeSet);
    icu_78_ctor_cbc22(special_add);
    let _special_add = rt::guard(special_add);
    rt::local!(ignore, UnicodeSet);
    icu_78_ctor_cbc22(ignore);
    let _ignore = rt::guard(ignore);
    rt::local!(supplementary_equivalents, UnicodeSet);
    icu_78_ctor_cbc22(supplementary_equivalents);
    let _supplementary_equivalents = rt::guard(supplementary_equivalents);
    let mut status = U_ZERO_ERROR;
    rt::local!(upper, UnicodeSet);
    {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"[\\p{Lu}]".as_ptr());
        ctor_UnicodeString_ref_UErrorCode_ref(upper, t_1.live(), &raw mut status);
    }
    let _upper = rt::guard(upper);
    rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
    // Iterate through all chars in BMP except surrogates.
    for i in 0..kNonBmpStart as i32 {
        if i >= kSurrogateStart as i32 && i <= kSurrogateEnd as i32 {
            // Ignore surrogate range
            continue;
        }
        set(current, i, i);
        closeOver(current, USET_SIMPLE_CASE_INSENSITIVE as i32);
        if RemoveSupplementary(current) {
            add(supplementary_equivalents, i);
        }
        // Check to see if all characters in the case-folding equivalence
        // class as defined by UnicodeSet::closeOver all map to the same
        // canonical value.
        let canonical = Canonicalize(i);
        let mut class_has_matching_canonical_char = false;
        let mut class_has_non_matching_canonical_char = false;
        let mut j: i32 = 0;
        while j < getRangeCount(current) {
            let mut c = getRangeStart(current, j);
            while c <= getRangeEnd(current, j) {
                'next: {
                    if c == i {
                        break 'next;
                    }
                    let other_canonical = Canonicalize(c);
                    if canonical == other_canonical {
                        class_has_matching_canonical_char = true;
                    } else {
                        class_has_non_matching_canonical_char = true;
                    }
                }
                c = c.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        // If any other character in i's equivalence class has a
        // different canonical value, then i needs special handling.  If
        // no other character shares a canonical value with i, we can
        // ignore i when adding alternatives for case-independent
        // comparison.  If at least one other character shares a
        // canonical value, then i needs special handling.
        if class_has_non_matching_canonical_char {
            if class_has_matching_canonical_char {
                add(special_add, i);
            } else {
                add(ignore, i);
            }
        }
    }
    // Verify that no Unicode equivalence class contains two non-trivial
    // JS equivalence classes. Every character in special_add has the
    // same canonical value as every other non-IgnoreSet character in
    // its Unicode equivalence class. Therefore, if we call closeOver on
    // a set containing no IgnoreSet characters, the only characters
    // that must be removed from the result are in IgnoreSet. This fact
    // is used in CaseFolding::CloseOver.
    let mut i: i32 = 0;
    while i < getRangeCount(special_add) {
        let mut c = getRangeStart(special_add, i);
        while c <= getRangeEnd(special_add, i) {
            let canonical = Canonicalize(c);
            set(current, c, c);
            closeOver(current, USET_SIMPLE_CASE_INSENSITIVE as i32);
            RemoveSupplementary(current);
            removeAll(current, ignore);
            let mut j: i32 = 0;
            while j < getRangeCount(current) {
                let mut c2 = getRangeStart(current, j);
                while c2 <= getRangeEnd(current, j) {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(canonical, Canonicalize(c2));
                    rt::check!(_cmp, V8_Fatal, c"canonical == Canonicalize(c2)");
                    c2 = c2.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
            c = c.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if is_rust {
        PrintRustSet(out, c"IGNORE_SET".as_ptr(), ignore);
        PrintRustSet(out, c"SUPPLEMENTARY_EQUIVALENTS_SET".as_ptr(), supplementary_equivalents);
        return;
    }
    PrintSet(out, c"IgnoreSet".as_ptr(), ignore);
    PrintSet(out, c"SupplementaryEquivalentsSet".as_ptr(), supplementary_equivalents);
}

pub unsafe fn WriteHeader(header_filename: *const i8) {
    rt::local!(out, ofstream);
    ofstream::ctor_i8_ptr(out, header_filename, ios_base::out);
    let _out = rt::guard(out);
    op_shl_i8_char_traits_i8(
        op_shl_char_traits_i8(ostream::__Cr_op_shl_fn_912af(out as *mut ostream, Some(hex)), setfill_i8(b'0' as i8)),
        setw(4),
    );
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"// Copyright 2020 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that\n".as_ptr()), c"// can be found in the LICENSE file.\n\n".as_ptr()), c"// Automatically generated by regexp/gen-regexp-special-case.cc\n\n".as_ptr()), c"// The following functions are used to build UnicodeSets\n".as_ptr()), c"// for special cases where the case-folding algorithm used by\n".as_ptr()), c"// UnicodeSet::closeOver(USET_SIMPLE_CASE_INSENSITIVE) does\n".as_ptr()), c"// not match the algorithm defined in ECMAScript 2020 21.2.2.8.2\n".as_ptr()), c"// (Runtime Semantics: Canonicalize) step 3.\n\n".as_ptr()), c"#ifdef V8_INTL_SUPPORT\n".as_ptr()), c"#include \"src/base/lazy-instance.h\"\n\n".as_ptr()), c"#include \"src/regexp/special-case.h\"\n\n".as_ptr()), c"#include \"unicode/uniset.h\"\n".as_ptr()), c"namespace v8 {\n".as_ptr()), c"namespace internal {\n".as_ptr()), c"namespace regexp {\n\n".as_ptr());
    PrintSpecial(out, false);
    ostream::__Cr_op_shl_fn_912af(out as *mut ostream, Some(dec));
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"\n".as_ptr()),
                    c"}  // namespace regexp\n".as_ptr(),
                ),
                c"}  // namespace internal\n".as_ptr(),
            ),
            c"}  // namespace v8\n".as_ptr(),
        ),
        c"#endif  // V8_INTL_SUPPORT\n".as_ptr(),
    );
}

pub unsafe fn WriteRust(filename: *const i8) {
    rt::local!(out, ofstream);
    ofstream::ctor_i8_ptr(out, filename, ios_base::out);
    let _out = rt::guard(out);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        out as *mut ostream,
                                        c"// Copyright 2020 the V8 project authors. All rights reserved.\n".as_ptr(),
                                    ),
                                    c"// Use of this source code is governed by a BSD-style license that\n".as_ptr(),
                                ),
                                c"// can be found in the LICENSE file.\n\n".as_ptr(),
                            ),
                            c"// Automatically generated by regexp/gen-regexp-special-case.cc\n\n".as_ptr(),
                        ),
                        c"// The characters, as ranges with both ends, for the special cases\n".as_ptr(),
                    ),
                    c"// where the case-folding algorithm used by\n".as_ptr(),
                ),
                c"// UnicodeSet::closeOver(USET_SIMPLE_CASE_INSENSITIVE) does not match\n".as_ptr(),
            ),
            c"// the algorithm defined in ECMAScript 2020 21.2.2.8.2 (Runtime\n".as_ptr(),
        ),
        c"// Semantics: Canonicalize) step 3.\n".as_ptr(),
    );
    PrintSpecial(out, true);
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 {
    if argc != 2 {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Usage: ".as_ptr()), *argv.add(0)),
            c" <output filename>\n".as_ptr(),
        );
        exit(1);
    }
    if basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*argv.add(1)).ends_with(c".rs".as_ptr()) {
        WriteRust(*argv.add(1));
    } else {
        WriteHeader(*argv.add(1));
    }
    0
}
