# Gramática de Lox (hasta el capítulo 8 inclusive)

## Sintaxis

### Programa y declaraciones

```
program        → declaration* EOF ;

declaration    → varDecl
               | statement ;

varDecl        → "var" IDENTIFIER ( "=" expression )? ";" ;
```

### Statements

```
statement      → exprStmt
               | printStmt
               | block ;

exprStmt       → expression ";" ;
printStmt      → "print" expression ";" ;
block          → "{" declaration* "}" ;
```

### Expresiones (de menor a mayor precedencia)

```
expression     → assignment ;

assignment     → IDENTIFIER "=" assignment
               | equality ;

equality       → comparison ( ( "!=" | "==" ) comparison )* ;
comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
term           → factor ( ( "-" | "+" ) factor )* ;
factor         → unary ( ( "/" | "*" ) unary )* ;

unary          → ( "!" | "-" ) unary
               | primary ;

primary        → "true" | "false" | "nil"
               | NUMBER | STRING
               | "(" expression ")"
               | IDENTIFIER ;
```

## Tabla de precedencia

Cuanto más abajo en la tabla, más fuerte "pega" el operador.

| Nivel | Regla        | Operadores           | Asociatividad |
|-------|--------------|----------------------|---------------|
| 1     | `assignment` | `=`                  | derecha       |
| 2     | `equality`   | `!=` `==`            | izquierda     |
| 3     | `comparison` | `>` `>=` `<` `<=`    | izquierda     |
| 4     | `term`       | `-` `+`              | izquierda     |
| 5     | `factor`     | `/` `*`              | izquierda     |
| 6     | `unary`      | `!` `-`              | derecha       |
| 7     | `primary`    | literales, `( )`, nombres | —        |

## Notación

| Símbolo    | Significado                    |
|------------|--------------------------------|
| `→`        | "se define como"               |
| `\|`       | alternativa                    |
| `( )`      | agrupación                     |
| `*`        | cero o más veces               |
| `?`        | cero o una vez                 |
| `"..."`    | token literal                  |
| MAYÚSCULAS | token que produce el scanner   |

## Cómo leerla en el parser

- Cada regla es una función, y cada una llama a la del nivel siguiente.
- `( ... )*` se traduce en un `while` (asociatividad izquierda).
- Que la regla se llame a sí misma a la derecha (`assignment`, `unary`) da asociatividad derecha.
