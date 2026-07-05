# Program

| | | |
|---|---|---|
| **program** | &rarr; | **declaration*** **EOF** |
| **declaration** | &rarr; | **varDecl** \| **statement** |
| **varDecl** | &rarr; | `"var"` **IDENTIFIER** ( `"="` **expression** )? `";"` |
| **statement** | &rarr; | **exprStmt** \| **printStmt** \| **block** |
| **exprStmt** | &rarr; | **expression** `";"` |
| **printStmt** | &rarr; | `"print"` **expression** `";"` |
| **block** | &rarr; | `"{"` **declaration*** `"}"` |

---

# Expression

| | | |
|---|---|---|
| **expression** | &rarr; | **assignment** |
| **assignment** | &rarr; | **IDENTIFIER** `"="` **assignment** \| **equality** |
| **equality** | &rarr; | **comparison** ( ( `"!="` \| `"=="` ) **comparison** )* |
| **comparison** | &rarr; | **term** ( ( `">"` \| `">="` \| `"<"` \| `"<="` ) **term** )* |
| **term** | &rarr; | **factor** ( ( `"-"` \| `"+"` ) **factor** )* |
| **factor** | &rarr; | **unary** ( ( `"/"` \| `"*"` ) **unary** )* |
| **unary** | &rarr; | ( `"!"` \| `"-"` ) **unary** \| **primary** |
| **primary**  | &rarr; | **NUMBER** \| **STRING** \| `"true"` \| `"false"` \| `"nil"` \| `"("` **expression** `")"` \| **IDENTIFIER** |
