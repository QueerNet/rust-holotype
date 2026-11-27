#ifndef HOLOTYPE_H
#define HOLOTYPE_H

#ifdef __cplusplus
extern "C" {
#endif

char* holotype_greet(const char* name);
void  holotype_free(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* HOLOTYPE_H */
