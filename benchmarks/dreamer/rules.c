#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <inttypes.h>
#include <limits.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { SLOTS = 64, RULES = 128, CHOICES = 8 };
enum { VALID = 0, MALFORMED = 2, CONFLICT = 3, UNCERTAIN = 4 };

typedef struct { int32_t values[SLOTS]; bool known[SLOTS]; } Facts;
typedef struct { unsigned out, a, b; } Rule;
typedef struct { unsigned slot; int32_t values[2]; } Choice;
typedef struct {
    Rule rules[RULES];
    Choice choices[CHOICES];
    unsigned head[SLOTS], next[3*RULES+1];
    unsigned nrules, nchoices, goal;
} Model;
typedef struct { int status; int32_t value; } Result;

static int bind(Facts *facts, unsigned slot, int64_t value) {
    if (value < INT32_MIN || value > INT32_MAX) return -1;
    if (facts->known[slot]) return facts->values[slot] == value ? 0 : -1;
    facts->known[slot] = true;
    facts->values[slot] = (int32_t)value;
    return 1;
}

static bool settle(const Model *m, Facts *facts) {
    unsigned pending[RULES], head = 0, tail = m->nrules;
    bool queued[RULES] = {0};
    for (unsigned i = 0; i < m->nrules; ++i) {
        pending[i] = i;
        queued[i] = true;
    }
    while (head < tail) {
        unsigned i = pending[head++ % RULES];
        queued[i] = false;
        Rule r = m->rules[i];
        unsigned slot;
        int64_t value;
        if (facts->known[r.a] && facts->known[r.b]) {
            slot = r.out;
            value = (int64_t)facts->values[r.a] + facts->values[r.b];
        } else if (facts->known[r.out] && facts->known[r.a]) {
            slot = r.b;
            value = (int64_t)facts->values[r.out] - facts->values[r.a];
        } else if (facts->known[r.out] && facts->known[r.b]) {
            slot = r.a;
            value = (int64_t)facts->values[r.out] - facts->values[r.b];
        } else {
            continue;
        }
        int changed = bind(facts,slot,value);
        if (changed < 0) return false;
        if (!changed) continue;
        for (unsigned edge = m->head[slot]; edge; edge = m->next[edge]) {
            unsigned affected = (edge-1)/3;
            if (!queued[affected]) {
                pending[tail++ % RULES] = affected;
                queued[affected] = true;
            }
        }
    }
    return true;
}

static Result evaluate(const Model *m, const Facts *facts, unsigned depth) {
    if (depth == m->nchoices) {
        if (!facts->known[m->goal]) return (Result){UNCERTAIN,0};
        for (unsigned i = 0; i < m->nrules; ++i) {
            Rule r = m->rules[i];
            if (!facts->known[r.out] || !facts->known[r.a] || !facts->known[r.b])
                return (Result){UNCERTAIN,0};
        }
        return (Result){VALID,facts->values[m->goal]};
    }
    Choice choice = m->choices[depth];
    Result answer = {CONFLICT,0};
    for (unsigned i = 0; i < 2; ++i) {
        Facts branch = *facts;
        int changed = bind(&branch,choice.slot,choice.values[i]);
        if (changed < 0 || (changed > 0 && !settle(m,&branch))) continue;
        Result result = evaluate(m,&branch,depth+1);
        if (result.status == UNCERTAIN ||
            (answer.status == VALID && result.status == VALID && answer.value != result.value))
            return (Result){UNCERTAIN,0};
        if (result.status == VALID) answer = result;
        if (choice.values[0] == choice.values[1]) break;
    }
    return answer;
}

static bool integer(const char *s, int32_t *value) {
    if (!s || (!(*s >= '0' && *s <= '9') && *s != '-')) return false;
    char *end;
    errno = 0;
    long n = strtol(s,&end,10);
    if (errno || end == s || *end || n < INT32_MIN || n > INT32_MAX) return false;
    *value = (int32_t)n;
    return true;
}

static bool slot(const char *s, unsigned *value) {
    int32_t index;
    if (!s || *s != 'v' || s[1]<'0' || s[1]>'9' ||
        (s[1]=='0' && s[2]) || !integer(s+1,&index) || index >= SLOTS)
        return false;
    *value = (unsigned)index;
    return true;
}

static Result solve(char *line) {
    Model model = { .goal = SLOTS };
    Facts facts = {0};
    bool contradiction = false;
    const char *spaces = " \t\r";
    char *context;
    for (char *part = strtok_r(line,";",&context); part; part = strtok_r(NULL,";",&context)) {
        char *tokens;
        char *op = strtok_r(part,spaces,&tokens);
        if (!op) continue;
        unsigned a,b,c;
        int32_t x,y;
        if (!slot(strtok_r(NULL,spaces,&tokens),&a)) return (Result){MALFORMED,0};
        if (!strcmp(op,"dream")) {
            if (model.goal != SLOTS) return (Result){MALFORMED,0};
            model.goal = a;
        } else if (!strcmp(op,"remember")) {
            if (!integer(strtok_r(NULL,spaces,&tokens),&x)) return (Result){MALFORMED,0};
            if (bind(&facts,a,x)<0) contradiction=true;
        } else if (!strcmp(op,"either")) {
            if (model.nchoices == CHOICES || !integer(strtok_r(NULL,spaces,&tokens),&x) ||
                !integer(strtok_r(NULL,spaces,&tokens),&y)) return (Result){MALFORMED,0};
            model.choices[model.nchoices++] = (Choice){a,{x,y}};
        } else if (!strcmp(op,"together")) {
            if (model.nrules == RULES || !slot(strtok_r(NULL,spaces,&tokens),&b) ||
                !slot(strtok_r(NULL,spaces,&tokens),&c) || a==b || b==c || a==c)
                return (Result){MALFORMED,0};
            unsigned index = model.nrules++;
            model.rules[index] = (Rule){a,b,c};
            const unsigned slots[] = {a,b,c};
            for (unsigned j = 0; j < 3; ++j) {
                unsigned edge = 3*index+j+1, key = slots[j];
                model.next[edge] = model.head[key];
                model.head[key] = edge;
            }
        } else {
            return (Result){MALFORMED,0};
        }
        if (strtok_r(NULL,spaces,&tokens)) return (Result){MALFORMED,0};
    }
    if (model.goal == SLOTS) return (Result){MALFORMED,0};
    if (contradiction || !settle(&model,&facts)) return (Result){CONFLICT,0};
    return evaluate(&model,&facts,0);
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    FILE *file = fopen(argv[1],"rb");
    if (!file) return 2;
    char *line = NULL;
    size_t capacity = 0;
    ssize_t length;
    while ((length = getline(&line,&capacity,file)) >= 0) {
        if (length && line[length-1] == '\n') line[--length] = 0;
        Result result = length <= 16384 ? solve(line) : (Result){MALFORMED,0};
        int written = result.status ? printf("!%d\n",result.status) : printf("%" PRId32 "\n",result.value);
        if (written < 0) break;
    }
    bool okay = !ferror(file) && !ferror(stdout) && fflush(stdout)==0;
    free(line);
    fclose(file);
    return okay ? 0 : 2;
}
