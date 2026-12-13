#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    char *report = malloc(8);
    strcpy(report, "disk ok");
    char *view = report;
    free(report);
    printf("%s\n", view);
    return 0;
}
