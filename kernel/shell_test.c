// SPDX-License-Identifier: Apache-2.0
// Hosted transcript test. Use the actual shell, compiled Nirmal command
// matcher and file store. Replace only the ring transition and devices.
#include "files.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern void shell_main(void);

#define BANNER "ਨਿਰਮਲ K5.1 | ਮਦਦ | help\n"
#define PROMPT "ਨਿਰਮਲ> "
#define BYE "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ\n"
#define OK "ਠੀਕ\n"
#define BAD "ਗਲਤ ਹੁਕਮ | ਮਦਦ\n"
#define MISSING "ਨਹੀਂ ਮਿਲਿਆ\n"
#define CLARIFY "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ? ਮਦਦ ਲਿਖੋ\n"
#define NEGATED CLARIFY
#define CONFIRM "ਪੱਕਾ ਮਿਟਾਵਾਂ? ਉਹੀ ਹੁਕਮ ਫਿਰ ਲਿਖੋ\n"
#define EMPTY "ਖਾਲੀ\n"
#define HELP "ਫਾਈਲਾਂ ਵਿਖਾਓ | ਫੋਲਡਰ ਬਣਾਓ | ਫਾਈਲ ਬਣਾਓ | ਲਿਖੋ\n" \
             "ਪੜ੍ਹੋ | ਮਿਟਾਓ | ਚਲਾਓ | ਜਾਣਕਾਰੀ | ਬੰਦ ਕਰੋ\n" \
             "ਨਾਂ ਬਦਲੋ | ਲਿਜਾਓ | ਕਾਪੀ ਕਰੋ | ਚਲਾਓ \"ਸਲਾਮ\"\n" \
             "ls mkdir new write cat rm mv cp run info exit\n"

struct step {
    const char *input, *output;
    int changed;
};
static const struct step *script;
static unsigned count, line, total, quits, calculations, greetings, info;
static int greet_status;
static char transcript[1024];
static size_t used;
static uint8_t before[FILES_SIZE], after[FILES_SIZE];

// A prompt closes the previous command. Compare both the exact reply
// and every byte in the snapshot, including bytes outside the target file.
static void check_reply(const char *suffix) {
    const char *wanted = line ? script[line-1].output : BANNER;
    size_t n = strlen(wanted);
    if (used != n + strlen(suffix) || memcmp(transcript, wanted, n) ||
        memcmp(transcript + n, suffix, strlen(suffix))) {
        fprintf(stderr, "shell line %u (%s): expected [%s%s], received [%.*s]\n",
                line, line ? script[line-1].input : "startup",
                wanted, suffix, (int)used, transcript);
        exit(1);
    }
    used = 0;
    files_save(after);
    if (line) assert((memcmp(before, after, FILES_SIZE) != 0) == script[line-1].changed);
    memcpy(before, after, FILES_SIZE);
}

long service(long number, void *address, unsigned length) {
    assert(!quits);
    if (number == PRINT) {
        assert(address && length && length <= 128 && used + length <= sizeof transcript);
        assert(((uintptr_t)address & 4095u) + length <= 4096u);
        memcpy(transcript + used, address, length);
        used += length;
        return length;
    }
    if (number == LINE) {
        assert(address && length == 255 && line < count);
        check_reply(PROMPT);
        const char *input = script[line++].input;
        size_t n = strlen(input);
        if (n > length) return -22;
        memcpy(address, input, n);  // No NUL supplied by the syscall.
        return (long)n;
    }
    if (number == FILE_OP) {
        assert(address && length == 196);
        struct request *r = address;
        if (r->op == FILES_MOVE || r->op == FILES_COPY)
            assert(r->tlen && r->tlen <= FILES_PATH);
        else
            assert(r->op >= FILES_LIST && r->op <= FILES_MKDIR);
        assert(r->plen <= FILES_PATH && r->tlen <= FILES_TEXT);
        if (r->op != FILES_LIST) assert(r->ordinal == 0);
        uint8_t out[FILES_TEXT];
        int rc = files_apply(1, r->op, r->path, r->plen, r->text, r->tlen, r->ordinal, out);
        if (rc > 0) {
            assert(rc <= FILES_TEXT);
            memcpy(r->text, out, (size_t)rc);
        }
        return rc;
    }
    assert(!address && !length);
    if (number == CALCULATE) {
        ++calculations;
        return 5050;
    }
    if (number == GREET) {
        ++greetings;
        return greet_status; // The separate guest application supplies its own output.
    }
    if (number == INFO) {
        ++info;
        return 0;
    }
    assert(number == QUIT && line == count);
    check_reply("");
    ++quits;
    return 0;
}

static void run(const struct step *steps, unsigned size) {
    script = steps;
    count = size;
    line = quits = 0;
    shell_main();
    assert(quits == 1 && line == count && used == 0);
    total += line;
}

#define RUN(steps) run(steps, sizeof(steps) / sizeof *(steps))
#define PATH "ਮੇਰਾ ਕੰਮ/ਅੱਜ  ਦੀ ਨੋਟ"
#define NAME64 "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
#define TEXT128 NAME64 NAME64

int main(void) {
    static _Alignas(4096) uint8_t pages[4097];
    assert(print_chunk(pages + 4095, 42) == 1);
    assert(print_chunk(pages, 256) == 128);
    assert(print_chunk(pages + 4096, 1) == 1);
    static const struct step language[] = {
        {"", "", 0}, {"    ", "", 0}, {"ਮਦਦ", HELP, 0}, {"help", HELP, 0},
        {"ਫਾਈਲਾਂ ਵਿਖਾਓ", EMPTY, 0}, {"ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", EMPTY, 0},
        {"ਫਾਈਲਾਂ ਦਿਖਾਓ", EMPTY, 0},
        {"  ਫੋਲਡਰ   ਬਣਾਓ    \"ਮੇਰਾ ਕੰਮ\"  ", OK, 1},
        {"ਫ਼ਾਈਲ ਬਣਾਓ \"" PATH "\"", OK, 1},
        {"ਫਾਈਲ ਬਣਾਓ \"" PATH "\"", "ਪਹਿਲਾਂ ਹੀ ਹੈ\n", 0},
        {"ls", "ਮੇਰਾ ਕੰਮ/\n" PATH "\n", 0},
        {"ਪੜ੍ਹੋ \"" PATH "\"", "\n", 0},
        {"ਫਾਈਲ ਲਿਖੋ \"" PATH "\"   \" ਅੱਖਰ  ੧ 😀 \" ", OK, 1},
        {"ਫ਼ਾਈਲ ਖੋਲ੍ਹੋ \"" PATH "\"", " ਅੱਖਰ  ੧ 😀 \n", 0},
        {"ਫਾਈਲ ਖੋਲ੍ਹੋ \"" PATH "\"", " ਅੱਖਰ  ੧ 😀 \n", 0},
        {"ਮਿਟਾਓ \"ਮੇਰਾ ਕੰਮ\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਮੇਰਾ ਕੰਮ\"", "ਫੋਲਡਰ ਖਾਲੀ ਨਹੀਂ\n", 0},
        {"ਲਿਖੋ \"" PATH "\" \"ਠੀਕ\"", OK, 1},
        {"ਖੋਲ੍ਹੋ \"" PATH "\"", OK, 0},
        {"ਮਿਟਾਓ \"" PATH "\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"" PATH "\"", OK, 1}, {"rm \"ਮੇਰਾ ਕੰਮ\"", CONFIRM, 0}, {"rm \"ਮੇਰਾ ਕੰਮ\"", OK, 1},
        {"ਬਣਾਓ \"a\"", OK, 1}, {"write \"a\" \"abc\"", OK, 1},
        {"cat \"a\"", "abc\n", 0}, {"write \"a\" \"\"", OK, 1},
        {"cat \"a\"", "\n", 0}, {"rm \"a\"", CONFIRM, 0}, {"rm \"a\"", OK, 1},
        {"mkdir \"d\"", OK, 1}, {"rm \"d\"", CONFIRM, 0}, {"rm \"d\"", OK, 1},
        {"ਜਾਣਕਾਰੀ", "", 0}, {"ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਵਿਖਾਓ", "", 0}, {"info", "", 0},
        {"ਚਲਾਓ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ \"ਹਿਸਾਬ\"", "5050\n", 0},
        {"run \"calc\"", "5050\n", 0}, {"run \"cal\"", MISSING, 0},
        {"ਚਲਾਓ \"ਸਲਾਮ\"", "", 0}, {"run \"greet\"", "", 0},
        {"run \"greetX\"", MISSING, 0},
        {"ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", EMPTY, 0}, {"ਫ਼ਾਈਲ ਬਣਾਓ \"z\"", OK, 1},
        {"ਫ਼ਾਈਲ ਲਿਖੋ \"z\" \"ਅ\"", OK, 1}, {"ਫ਼ਾਈਲ ਖੋਲ੍ਹੋ \"z\"", "ਅ\n", 0},
        {"ਫ਼ਾਈਲ ਲਿਖੋ \"z\" \"ੲ\"", OK, 1}, {"ਫਾਈਲ ਮਿਟਾਓ \"z\"", CONFIRM, 0}, {"ਫਾਈਲ ਮਿਟਾਓ \"z\"", OK, 1},
        {"ਫ਼ਾਈਲ ਮਿਟਾਓ \"z\"", CONFIRM, 0}, {"ਫ਼ਾਈਲ ਮਿਟਾਓ \"z\"", MISSING, 0}, {"ਫ਼ਾਈਲ ਮਿਟਾਓ \"z\"", CONFIRM, 0}, {"ਫ਼ਾਈਲ ਮਿਟਾਓ \"z\"", MISSING, 0},
        {"ਬੰਦ ਕਰੋ", BYE, 0}
    };
    RUN(language);
    assert(info == 3 && calculations == 3 && greetings == 2);

    static const struct step transfers[] = {
        {"mkdir \"ਮੇਰਾ ਕੰਮ\"", OK, 1}, {"new \"" PATH "\"", OK, 1},
        {"write \"" PATH "\" \"ਪਾਣੀ\"", OK, 1},
        {"ਕਾਪੀ ਕਰੋ \"ਮੇਰਾ ਕੰਮ\" \"ਸਾਂਭ\"", OK, 1},
        {"ਨਾਂ ਬਦਲੋ \"ਸਾਂਭ\" \"ਪੁਰਾਣਾ\"", OK, 1},
        {"ਨਾਮ ਬਦਲੋ \"ਪੁਰਾਣਾ/ਅੱਜ  ਦੀ ਨੋਟ\" \"ਪੁਰਾਣਾ/ਕੱਲ੍ਹ\"", OK, 1},
        {"ਨਾਂ ਬਦਲ ਦਿਓ \"ਪੁਰਾਣਾ/ਕੱਲ੍ਹ\" \"ਪੁਰਾਣਾ/ਅੱਜ  ਦੀ ਨੋਟ\"", OK, 1},
        {"ਨਾਮ ਬਦਲੋ \"ਪੁਰਾਣਾ/ਅੱਜ  ਦੀ ਨੋਟ\" \"ਪੁਰਾਣਾ/ਕੱਲ੍ਹ\"", OK, 1},
        {"ਲਿਜਾਓ \"ਪੁਰਾਣਾ/ਕੱਲ੍ਹ\" \"ਮੇਰਾ ਕੰਮ/ਨਵਾਂ\"", OK, 1},
        {"cat \"ਮੇਰਾ ਕੰਮ/ਨਵਾਂ\"", "ਪਾਣੀ\n", 0},
        {"ਨਾਮ ਬਦਲ ਲਵੋ \"ਮੇਰਾ ਕੰਮ/ਨਵਾਂ\" \"a\"", OK, 1},
        {"ਨਕਲ ਕਰੋ \"a\" \"b\"", OK, 1},
        {"ਨਕਲ ਬਣਾਓ \"a\" \"c2\"", OK, 1}, {"cat \"c2\"", "ਪਾਣੀ\n", 0}, {"ਹਟਾਓ \"c2\"", CLARIFY, 0}, {"ਹਟਾਓ \"c2\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"c2\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"c2\"", OK, 1},
        {"ਨਕਲ ਬਣਾ ਦਿਓ \"a\" \"c3\"", OK, 1}, {"cat \"c3\"", "ਪਾਣੀ\n", 0}, {"ਹਟਾਓ \"c3\"", CLARIFY, 0}, {"ਹਟਾਓ \"c3\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"c3\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"c3\"", OK, 1}, {"write \"b\" \"ਚਾਹ\"", OK, 1},
        {"cat \"a\"", "ਪਾਣੀ\n", 0}, {"cat \"b\"", "ਚਾਹ\n", 0},
        {"cp \"a\" \"b\"", "ਪਹਿਲਾਂ ਹੀ ਹੈ\n", 0}, {"mv \"a\" \"b\"", "ਪਹਿਲਾਂ ਹੀ ਹੈ\n", 0},
        {"mv \"a\" \"a\"", "ਪਹਿਲਾਂ ਹੀ ਹੈ\n", 0}, {"cp \"a\" \"b/c\"", BAD, 0},
        {"cp \"a\" \"d/f\"", MISSING, 0}, {"cp \"ਮੇਰਾ ਕੰਮ\" \"ਮੇਰਾ ਕੰਮ/child\"", BAD, 0},
        {"mv \"a\"", BAD, 0}, {"mv \"a\"\"b\"", BAD, 0}, {"mv \"a\" \"\"", BAD, 0},
        {"cp \"a\" \"x\" \"more\"", BAD, 0}, {"mv \"a\" \"../x\"", BAD, 0},
        {"mv \"a\" \"" NAME64 "x\"", BAD, 0}, {"cp \"a\" \"" NAME64 "x\"", BAD, 0},
        {"  cp   \"a\"  \"" NAME64 "\"  ", OK, 1}, {"cat \"" NAME64 "\"", "ਪਾਣੀ\n", 0},
        {"rename \"" NAME64 "\" \"c\"", OK, 1}, {"mv \"c\" \"ਪੁਰਾਣਾ/g\"", OK, 1},
        {"rm \"ਪੁਰਾਣਾ/g\"", CONFIRM, 0}, {"rm \"ਪੁਰਾਣਾ/g\"", OK, 1}, {"rm \"ਪੁਰਾਣਾ\"", CONFIRM, 0}, {"rm \"ਪੁਰਾਣਾ\"", OK, 1},
        {"rm \"" PATH "\"", CONFIRM, 0}, {"rm \"" PATH "\"", OK, 1}, {"rm \"ਮੇਰਾ ਕੰਮ\"", CONFIRM, 0}, {"rm \"ਮੇਰਾ ਕੰਮ\"", OK, 1},
        {"rm \"a\"", CONFIRM, 0}, {"rm \"a\"", OK, 1}, {"rm \"b\"", CONFIRM, 0}, {"rm \"b\"", OK, 1}, {"ls", EMPTY, 0}, {"exit", BYE, 0}
    };
    RUN(transfers);

    static const struct step rejected[] = {
        {"new \"keep\"", OK, 1}, {"write \"keep\" \"saved\"", OK, 1},
        {"write keep \"bad\"", CLARIFY, 0}, {"write \"keep\" \"bad\" extra", BAD, 0},
        {"write \"keep\"\"bad\"", BAD, 0}, {"write \"keep\" \"bad", BAD, 0},
        {"write \"keep\" \"\xe0\xa8\"", BAD, 0}, {"write \"keep\"", BAD, 0},
        {"rm\"keep\"", BAD, 0}, {"rm \"keep\" \"other\"", BAD, 0},
        {"rm \"keep", BAD, 0}, {"new \"\"", BAD, 0}, {"new \"../bad\"", BAD, 0},
        {"new \"d/f\"", MISSING, 0}, {"new \"\xc0\xaf\"", BAD, 0},
        {"info \"extra\"", BAD, 0}, {"exit \"a\"", BAD, 0}, {"run", BAD, 0},
        {"run \"greet\" \"extra\"", BAD, 0}, {"ਚਲਾਓ \"ਸਲਾਮ\"", BAD, 0},
        {"ls \"a\"", BAD, 0}, {"lsx", CLARIFY, 0}, {"ਲਿਖ", CLARIFY, 0},
        {TEXT128, CLARIFY, 0}, {TEXT128 TEXT128, BAD, 0},
        {"cat \"keep\"", "saved\n", 0}, {"rm \"keep\"", CONFIRM, 0}, {"rm \"keep\"", OK, 1}, {"ਬਾਹਰ", BYE, 0}
    };
    greet_status = -1;
    RUN(rejected);
    assert(info == 3 && calculations == 3 && greetings == 3);

    static const struct step dialect[] = {
        {"ਵਖਾਓ", EMPTY, 0},
        {"ਬਣਾ ਦਿਓ \"ਬੋਲੀ\"", OK, 1}, {"ਲਿਖ ਦਿਓ \"ਬੋਲੀ\" \"ਸਤਿ\"", OK, 1}, {"ਲਿਖ ਲਓ \"ਬੋਲੀ\" \"ਸਤਿ\"", OK, 0}, {"ਫਾਈਲ ਲਿਖ ਦਿਓ \"ਬੋਲੀ\" \"ਸਤਿ\"", OK, 0}, {"ਲਿਖ ਲੈ \"ਬੋਲੀ\" \"ਸਤਿ\"", OK, 0}, {"ਫਾਈਲ ਲਿਖ ਲਓ \"ਬੋਲੀ\" \"ਸਤਿ\"", OK, 0},
        {"ਪੜ੍ਹ ਲਓ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਪੜ੍ਹ ਲਵੋ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0},
        {"ਖੋਲ੍ਹ ਦਿਓ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਪੜ੍ਹ ਦਿਓ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਖੋਲ੍ਹ ਲਓ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਖੋਲ੍ਹ ਲਵੋ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਪੜ੍ਹ ਲੈ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਖੋਲ੍ਹ ਲੈ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0}, {"ਦਿਖਾ ਦਿਓ", "ਬੋਲੀ\n", 0}, {"ਸੂਚੀ ਵਿਖਾਓ", "ਬੋਲੀ\n", 0}, {"ਸੂਚੀ ਦਿਖਾਓ", "ਬੋਲੀ\n", 0}, {"ਵਿਖਾ ਦਿਓ", "ਬੋਲੀ\n", 0}, {"ਸੂਚੀ ਵਿਖਾ ਦਿਓ", "ਬੋਲੀ\n", 0}, {"ਸੂਚੀ ਦਿਖਾ ਦਿਓ", "ਬੋਲੀ\n", 0}, {"ਫਾਈਲਾਂ ਵਿਖਾ ਦਿਓ", "ਬੋਲੀ\n", 0},
        {"ਮਿਟਾਓ ਨਾ \"ਬੋਲੀ\"", NEGATED, 0},
        {"ਨਾ ਮਿਟਾਓ \"ਬੋਲੀ\"", NEGATED, 0},
        {"ਬੋਲੀ ਨਹੀਂ ਮਿਟਾਓ", NEGATED, 0},
        {"ਪੜ੍ਹ ਲਓ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0},
        {"ਮਿਟਾਓ \"ਬੋਲੀ\"", CONFIRM, 0},
        {"ਹਟਾ ਦਿਓ \"ਬੋਲੀ\"", CLARIFY, 0}, {"ਹਟਾ ਦਿਓ \"ਬੋਲੀ\"", CLARIFY, 0},
        {"ਹਟਾ ਲਓ \"ਬੋਲੀ\"", CLARIFY, 0}, {"ਨਾ ਹਟਾਓ \"ਬੋਲੀ\"", NEGATED, 0},
        {"ਪੜ੍ਹੋ \"ਬੋਲੀ\"", "ਸਤਿ\n", 0},
        {"ਮਿਟਾਓ \"ਬੋਲੀ\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਬੋਲੀ\"", OK, 1}, {"ਵਖਾਓ", EMPTY, 0},
        {"ਬਣਾ ਦਿਓ \"ਨਕਲ\"", OK, 1}, {"ਨਾਮ ਬਦਲ ਦਿਓ \"ਨਕਲ\" \"ਨਕਲ3\"", OK, 1},
        {"ਹਟਾਓ \"ਨਕਲ3\"", CLARIFY, 0}, {"ਹਟਾਓ \"ਨਕਲ3\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"ਨਕਲ3\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਨਕਲ3\"", OK, 1},
        {"ਨਵੀਂ ਫਾਈਲ ਬਣਾ ਲਓ \"ਨਕਲ2\"", OK, 1}, {"ਮਿਟਾ ਲੈ \"ਨਕਲ2\"", CONFIRM, 0}, {"ਮਿਟਾ ਲੈ \"ਨਕਲ2\"", OK, 1},
        {"ਚਲਾ ਦਿਓ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਸ਼ੁਰੂ ਕਰੋ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਸ਼ੁਰੂ ਕਰ ਦਿਓ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਚਲਾ ਲਓ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਚਲਾ ਲਵੋ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਸ਼ੁਰੂ ਕਰ ਲਓ \"ਹਿਸਾਬ\"", "5050\n", 0}, {"ਸ਼ੁਰੂ ਕਰ ਲਵੋ \"ਹਿਸਾਬ\"", "5050\n", 0},
        {"ਫੋਲਡਰ ਬਣਾ ਦਿਓ \"ਥਾਂ\"" , OK, 1}, {"ਮਦਦ ਕਰੋ", HELP, 0},
        {"ਸਹਾਇਤਾ", HELP, 0}, {"ਸਹਾਇਤਾ ਕਰੋ", HELP, 0}, {"ਮਦਦ ਕਰ ਦਿਓ", HELP, 0}, {"ਸਹਾਇਤਾ ਕਰ ਦਿਓ", HELP, 0}, {"ਮਦਦ ਦਿਓ", HELP, 0}, {"ਸਹਾਇਤਾ ਦਿਓ", HELP, 0}, {"ਜਾਣਕਾਰੀ ਵਿਖਾਓ", "", 0}, {"ਜਾਣਕਾਰੀ ਦਿਓ", "", 0}, {"ਜਾਣਕਾਰੀ ਦਿਖਾਓ", "", 0}, {"ਜਾਣਕਾਰੀ ਵਿਖਾ ਦਿਓ", "", 0}, {"ਜਾਣਕਾਰੀ ਦਿਖਾ ਦਿਓ", "", 0}, {"ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਦਿਖਾਓ", "", 0}, {"ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਦਿਓ", "", 0},
        {"ਫੋਲਡਰ ਬਣਾ ਲਓ \"ਥਾਂ2\"", OK, 1}, {"ਨਵਾਂ ਫੋਲਡਰ ਬਣਾ ਲਓ \"ਥਾਂ3\"", OK, 1},
        {"ਹਟਾਓ \"ਥਾਂ3\"", CLARIFY, 0}, {"ਹਟਾਓ \"ਥਾਂ3\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"ਥਾਂ3\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਥਾਂ3\"", OK, 1},
        {"ਹਟਾਓ \"ਥਾਂ2\"", CLARIFY, 0}, {"ਹਟਾਓ \"ਥਾਂ2\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"ਥਾਂ2\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਥਾਂ2\"", OK, 1},
        {"ਹਟਾਓ \"ਥਾਂ\"", CLARIFY, 0}, {"ਹਟਾਓ \"ਥਾਂ\"", CLARIFY, 0}, {"ਮਿਟਾਓ \"ਥਾਂ\"", CONFIRM, 0}, {"ਮਿਟਾਓ \"ਥਾਂ\"", OK, 1},
        {"ਅਣਜਾਣ ਹੁਕਮ", CLARIFY, 0}, {"ਬਾਹਰ ਜਾ ਲਓ", BYE, 0}
    };
    RUN(dialect);

    static const struct step limits[] = {
        {"new \"" NAME64 "x\"", BAD, 0}, {"new \"" NAME64 "\"", OK, 1},
        {"write \"" NAME64 "\" \"" TEXT128 "\"", OK, 1},
        {"write \"" NAME64 "\" \"" TEXT128 "x\"", BAD, 0},
        {"cat \"" NAME64 "\"", TEXT128 "\n", 0},
        {"rm \"" NAME64 "\"", CONFIRM, 0}, {"rm \"" NAME64 "\"", OK, 1}, {"ls", EMPTY, 0}, {"exit", BYE, 0}
    };
    RUN(limits);
    for (unsigned i = 0; i < FILES_SLOTS; ++i) {
        uint8_t name = (uint8_t)('a' + i);
        assert(files_apply(2, FILES_CREATE, &name, 1, NULL, 0, 0, NULL) == 0);
    }
    static const struct step full[] = {
        {"ls", EMPTY, 0}, {"cat \"a\"", BAD, 0}, {"rm \"b\"", CONFIRM, 0}, {"rm \"b\"", BAD, 0},
        {"mv \"a\" \"c\"", BAD, 0}, {"cp \"a\" \"x\"", BAD, 0},
        {"new \"extra\"", "ਥਾਂ ਨਹੀਂ\n", 0}, {"exit", BYE, 0}
    };
    RUN(full);
    printf("shell PASS (%u commands, aliases, quoted UTF-8, rejection, limits, ownership)\n", total);
    return 0;
}
