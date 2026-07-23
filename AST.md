# Program

| | | |
|---|---|---|
| **program** | &rarr; | **declaration*** **EOF** |
| **declaration** | &rarr; | **classDecl** \| **funDecl** \| **varDecl** \| **statement** |
| **classDecl** | &rarr; | `"class"` **IDENTIFIER** ( `"<"` **IDENTIFIER** )? `"{"` **function*** `"}"` |
| **funDecl** | &rarr; | `"fun"` **function** |
| **function** | &rarr; | **IDENTIFIER** `"("` **parameters**? `")"` **block** |
| **parameters** | &rarr; | **IDENTIFIER** ( `","` **IDENTIFIER** )* |
| **varDecl** | &rarr; | `"var"` **IDENTIFIER** ( `"="` **expression** )? `";"` |
| **statement** | &rarr; | **exprStmt** \| **forStmt** \| **ifStmt** \| **printStmt** \| **returnStmt** \| **whileStmt** \| **block** |
| **exprStmt** | &rarr; | **expression** `";"` |
| **forStmt** | &rarr; | `"for"` `"("` ( **varDecl** \| **exprStmt** \| `";"` ) **expression**? `";"` **expression**? `")"` **statement** |
| **ifStmt** | &rarr; | `"if"` `"("` **expression** `")"` **statement** ( `"else"` **statement** )? |
| **printStmt** | &rarr; | `"print"` **expression** `";"` |
| **returnStmt** | &rarr; | `"return"` **expression**? `";"` |
| **whileStmt** | &rarr; | `"while"` `"("` **expression** `")"` **statement** |
| **block** | &rarr; | `"{"` **declaration*** `"}"` |


---

# Expression

| | | |
|---|---|---|
| **expression** | &rarr; | **assignment** |
| **assignment** | &rarr; | **IDENTIFIER** `"="` **assignment** \| **logic_or** |
| **assignment** | &rarr; | ( **call** `"."` )? **IDENTIFIER** `"="` **assignment** \| **logic_or** |
| **logic_or** | &rarr; | **logic_and** ( `"or"` **logic_and** )* |
| **logic_and** | &rarr; | **equality** ( `"and"` **equality** )* |
| **equality** | &rarr; | **comparison** ( ( `"!="` \| `"=="` ) **comparison** )* |
| **comparison** | &rarr; | **term** ( ( `">"` \| `">="` \| `"<"` \| `"<="` ) **term** )* |
| **term** | &rarr; | **factor** ( ( `"-"` \| `"+"` ) **factor** )* |
| **factor** | &rarr; | **unary** ( ( `"/"` \| `"*"` ) **unary** )* |
| **unary** | &rarr; | ( `"!"` \| `"-"` ) **unary** \| **call** |
| **call** | &rarr; | **primary** ( `"("` **arguments**? `")"` \| `"."` **IDENTIFIER** )* |
| **primary**  | &rarr; | **NUMBER** \| **STRING** \| `"true"` \| `"false"` \| `"nil"` \| `"this"` \| `"("` **expression** `")"` \| **IDENTIFIER** \| `"super"` `"."` **IDENTIFIER** |
| **arguments** | &rarr; | **expression** ( `","` **expression** )* |
