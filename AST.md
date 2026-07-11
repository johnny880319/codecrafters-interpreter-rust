# Program

| | | |
|---|---|---|
| **program** | &rarr; | **declaration*** **EOF** |
| **declaration** | &rarr; | **varDecl** \| **statement** |
| **varDecl** | &rarr; | `"var"` **IDENTIFIER** ( `"="` **expression** )? `";"` |
| **statement** | &rarr; | **exprStmt** \| **printStmt** \| **block** \| **ifStmt** \| **whileStmt** \| **forStmt** |
| **exprStmt** | &rarr; | **expression** `";"` |
| **printStmt** | &rarr; | `"print"` **expression** `";"` |
| **block** | &rarr; | `"{"` **declaration*** `"}"` |
| **ifStmt** | &rarr; | `"if"` `"("` **expression** `")"` **statement** ( `"else"` **statement** )? |
| **whileStmt** | &rarr; | `"while"` `"("` **expression** `")"` **statement** |
| **forStmt** | &rarr; | `"for"` `"("` ( **varDecl** \| **exprStmt** \| `";"` ) **expression**? `";"` **expression**? `")"` **statement** |


---

# Expression

| | | |
|---|---|---|
| **expression** | &rarr; | **assignment** |
| **assignment** | &rarr; | **IDENTIFIER** `"="` **assignment** \| **logic_or** |
| **logic_or** | &rarr; | **logic_and** ( `"or"` **logic_and** )* |
| **logic_and** | &rarr; | **equality** ( `"and"` **equality** )* |
| **equality** | &rarr; | **comparison** ( ( `"!="` \| `"=="` ) **comparison** )* |
| **comparison** | &rarr; | **term** ( ( `">"` \| `">="` \| `"<"` \| `"<="` ) **term** )* |
| **term** | &rarr; | **factor** ( ( `"-"` \| `"+"` ) **factor** )* |
| **factor** | &rarr; | **unary** ( ( `"/"` \| `"*"` ) **unary** )* |
| **unary** | &rarr; | ( `"!"` \| `"-"` ) **unary** \| **primary** |
| **primary**  | &rarr; | **NUMBER** \| **STRING** \| `"true"` \| `"false"` \| `"nil"` \| `"("` **expression** `")"` \| **IDENTIFIER** |
