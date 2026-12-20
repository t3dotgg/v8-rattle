// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/gen-regexp-special-case.cc

use crate::imports::{
    add, cerr, char32_at, close_over, construct_4, construct_from_i32, construct_from_str_2, construct_with_pattern,
    exit, get_range_count, get_range_end, get_range_start, get_root, remove_all, remove_i32, set, to_upper,
};
use crate::lib::fstream::basic_ofstream;
use crate::lib::iomanip::{print___iom_t6, print_i8, setfill, setw};
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_success};
use crate::src::base::logging::{check_4, check_eq, check_le_2};

pub const SURROGATE_START: u32 = 0xd800;

pub const SURROGATE_END: u32 = 0xdfff;

pub const NON_BMP_START: u32 = 0x10000;

/// This implements ECMA_SCRIPT 2020 21.2.2.8.2 (Runtime Semantics:
/// Canonicalize) step 3, which is used to determine whether
/// characters match when ignoreCase is true and unicode is false.
pub unsafe fn canonicalize(ch: i32) -> i32 {
    // a. Assert: ch is a UTF-16 code unit.
    check_le_2!(ch, 0xffff, c"ch <= 0xffff");
    // b. Let s be the String value consisting of the single code unit ch.
    rt::object!(UnicodeString, s = construct_from_i32(ch));
    // c. Let u be the same result produced as if by performing the algorithm
    // for String.prototype.toUpperCase using s as the this value.
    // d. Assert: Type(u) is String.
    let u = to_upper(s, get_root());
    // e. If u does not consist of a single code unit, return ch.
    if UnicodeString::length(u) != 1 {
        return ch;
    }
    // f. Let cu be u's single code unit element.
    let cu = char32_at(u, 0);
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
pub unsafe fn remove_supplementary(set: *mut UnicodeSet) -> bool {
    let first_supplementary = NON_BMP_START as i32;
    if UnicodeSet::contains_some(set, first_supplementary, 0x10ffff) == 0 {
        return false;
    }
    remove_i32(set, first_supplementary, 0x10ffff);
    true
}

/// The following code generates "src/regexp/special-case.cc".
pub unsafe fn print_set(out: *mut basic_ofstream, name: *const i8, set: *const UnicodeSet) {
    print_str(
        print_str(
            print_str(print_str(out as *mut basic_ostream, c"icu::UnicodeSet Build".as_ptr()), name),
            c"() {\n".as_ptr(),
        ),
        c"  icu::UnicodeSet set;\n".as_ptr(),
    );
    let mut i: i32 = 0;
    while i < get_range_count(set) {
        if get_range_start(set, i) == get_range_end(set, i) {
            print_str(
                basic_ostream::shl_i32(
                    print_str(out as *mut basic_ostream, c"  set.add(0x".as_ptr()),
                    get_range_start(set, i),
                ),
                c");\n".as_ptr(),
            );
        } else {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(out as *mut basic_ostream, c"  set.add(0x".as_ptr()),
                            get_range_start(set, i),
                        ),
                        c", 0x".as_ptr(),
                    ),
                    get_range_end(set, i),
                ),
                c");\n".as_ptr(),
            );
        }
        i += 1;
    }
    print_str(
        print_str(print_str(out as *mut basic_ostream, c"  set.freeze();\n".as_ptr()), c"  return set;\n".as_ptr()),
        c"}\n\n".as_ptr(),
    );
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(print_str(out as *mut basic_ostream, c"struct ".as_ptr()), name),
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
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(out as *mut basic_ostream, c"//static\n".as_ptr()),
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
pub unsafe fn print_rust_set(out: *mut basic_ofstream, name: *const i8, set: *const UnicodeSet) {
    basic_ostream::shl_2(
        print_str(
            basic_ostream::shl_i32(
                basic_ostream::shl_2(
                    print_str(
                        print_str(print_str(out as *mut basic_ostream, c"\npub static ".as_ptr()), name),
                        c": [(i32, i32); ".as_ptr(),
                    ),
                    Some(dec),
                ),
                get_range_count(set),
            ),
            c"] = [\n".as_ptr(),
        ),
        Some(hex),
    );
    let mut i: i32 = 0;
    while i < get_range_count(set) {
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(out as *mut basic_ostream, c"    (0x".as_ptr()),
                        get_range_start(set, i),
                    ),
                    c", 0x".as_ptr(),
                ),
                get_range_end(set, i),
            ),
            c"),\n".as_ptr(),
        );
        i += 1;
    }
    print_str(out as *mut basic_ostream, c"];\n".as_ptr());
}

pub unsafe fn print_special(out: *mut basic_ofstream, is_rust: bool) {
    rt::object!(UnicodeSet, current = construct_4());
    rt::object!(UnicodeSet, special_add = construct_4());
    rt::object!(UnicodeSet, ignore = construct_4());
    rt::object!(UnicodeSet, supplementary_equivalents = construct_4());
    let mut status = U_ZERO_ERROR;
    rt::local!(upper, UnicodeSet);
    {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"[\\p{Lu}]".as_ptr());
        construct_with_pattern(upper, t.live(), &raw mut status);
    }
    let _upper = rt::guard(upper);
    check_4!(u_success(status), c"U_SUCCESS(status)");
    // Iterate through all chars in BMP except surrogates.
    for i in 0..NON_BMP_START as i32 {
        if i >= SURROGATE_START as i32 && i <= SURROGATE_END as i32 {
            // Ignore surrogate range
            continue;
        }
        set(current, i, i);
        close_over(current, USET_SIMPLE_CASE_INSENSITIVE as i32);
        if remove_supplementary(current) {
            add(supplementary_equivalents, i);
        }
        // Check to see if all characters in the case-folding equivalence
        // class as defined by UnicodeSet::closeOver all map to the same
        // canonical value.
        let canonical = canonicalize(i);
        let mut class_has_matching_canonical_char = false;
        let mut class_has_non_matching_canonical_char = false;
        let mut j: i32 = 0;
        while j < get_range_count(current) {
            let mut c = get_range_start(current, j);
            while c <= get_range_end(current, j) {
                'next: {
                    if c == i {
                        break 'next;
                    }
                    let other_canonical = canonicalize(c);
                    if canonical == other_canonical {
                        class_has_matching_canonical_char = true;
                    } else {
                        class_has_non_matching_canonical_char = true;
                    }
                }
                c = c.wrapping_add(1);
            }
            j += 1;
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
    // a set containing no ignore_set characters, the only characters
    // that must be removed from the result are in ignore_set. This fact
    // is used in CaseFolding::close_over.
    let mut i: i32 = 0;
    while i < get_range_count(special_add) {
        let mut c = get_range_start(special_add, i);
        while c <= get_range_end(special_add, i) {
            let canonical = canonicalize(c);
            set(current, c, c);
            close_over(current, USET_SIMPLE_CASE_INSENSITIVE as i32);
            remove_supplementary(current);
            remove_all(current, ignore);
            let mut j: i32 = 0;
            while j < get_range_count(current) {
                let mut c2 = get_range_start(current, j);
                while c2 <= get_range_end(current, j) {
                    check_eq!(canonical, canonicalize(c2), c"canonical == Canonicalize(c2)");
                    c2 = c2.wrapping_add(1);
                }
                j += 1;
            }
            c = c.wrapping_add(1);
        }
        i += 1;
    }
    if is_rust {
        print_rust_set(out, c"IGNORE_SET".as_ptr(), ignore);
        print_rust_set(out, c"SUPPLEMENTARY_EQUIVALENTS_SET".as_ptr(), supplementary_equivalents);
        return;
    }
    print_set(out, c"IgnoreSet".as_ptr(), ignore);
    print_set(out, c"SupplementaryEquivalentsSet".as_ptr(), supplementary_equivalents);
}

pub unsafe fn write_header(header_filename: *const i8) {
    rt::object!(out = basic_ofstream::construct_with_s(header_filename, ios_base::OUT));
    print___iom_t6(print_i8(basic_ostream::shl_2(out as *mut basic_ostream, Some(hex)), setfill(b'0' as i8)), setw(4));
    print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(out as *mut basic_ostream, c"// Copyright 2020 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that\n".as_ptr()), c"// can be found in the LICENSE file.\n\n".as_ptr()), c"// Automatically generated by regexp/gen-regexp-special-case.cc\n\n".as_ptr()), c"// The following functions are used to build UnicodeSets\n".as_ptr()), c"// for special cases where the case-folding algorithm used by\n".as_ptr()), c"// UnicodeSet::closeOver(USET_SIMPLE_CASE_INSENSITIVE) does\n".as_ptr()), c"// not match the algorithm defined in ECMAScript 2020 21.2.2.8.2\n".as_ptr()), c"// (Runtime Semantics: Canonicalize) step 3.\n\n".as_ptr()), c"#ifdef V8_INTL_SUPPORT\n".as_ptr()), c"#include \"src/base/lazy-instance.h\"\n\n".as_ptr()), c"#include \"src/regexp/special-case.h\"\n\n".as_ptr()), c"#include \"unicode/uniset.h\"\n".as_ptr()), c"namespace v8 {\n".as_ptr()), c"namespace internal {\n".as_ptr()), c"namespace regexp {\n\n".as_ptr());
    print_special(out, false);
    basic_ostream::shl_2(out as *mut basic_ostream, Some(dec));
    print_str(
        print_str(
            print_str(
                print_str(print_str(out as *mut basic_ostream, c"\n".as_ptr()), c"}  // namespace regexp\n".as_ptr()),
                c"}  // namespace internal\n".as_ptr(),
            ),
            c"}  // namespace v8\n".as_ptr(),
        ),
        c"#endif  // V8_INTL_SUPPORT\n".as_ptr(),
    );
}

pub unsafe fn write_rust(filename: *const i8) {
    rt::object!(out = basic_ofstream::construct_with_s(filename, ios_base::OUT));
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        out as *mut basic_ostream,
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
    print_special(out, true);
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 {
    if argc != 2 {
        print_str(print_str(print_str(cerr.p(), c"Usage: ".as_ptr()), *argv.add(0)), c" <output filename>\n".as_ptr());
        exit(1);
    }
    if basic_string_view::<i8, CharTraitsI8>::from_s(*argv.add(1)).ends_with_str(c".rs".as_ptr()) {
        write_rust(*argv.add(1));
    } else {
        write_header(*argv.add(1));
    }
    0
}
