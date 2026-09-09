-hello = Hola
-if-you-recognize-this-action = Si reconoces esta acción, puedes ignorar este mensaje.
-welcome-to-bofe = ¡Bienvenido a Bofe!

new-confirmation-email-body =
    {-hello} @{$username},

    Use este código para {$action ->
        [confirm_your_email] confirmar tu correo electrónico
        [confirm_your_login] confirmar tu inicio de sesión
        [reset_your_password] restablecer tu contraseña
        *[other] {$action}
    }:

    {$code}

    Si no reconoces esta acción, puedes ignorar este mensaje.

new-confirmation-email-subject = Código de confirmación

new-password-email-body =
    {-hello} @{$username},

    Tu nueva contraseña es:

    {$password}

    Por favor, manténlo en un lugar seguro y cambialo cuando puedas.

    Si tienes alguna pregunta, por favor contáctanos en la siguiente dirección de correo electrónico: {$support-email}

new-password-email-subject = Contraseña nueva

new-session-email-body =
    {-hello} @{$username},

    Alguien ha iniciado una nueva sesión desde:

    {$location}

    {-if-you-recognize-this-action}

    Si no, por favor contáctanos a la siguiente dirección de correo electrónico: {$support-email}

new-session-subject = Nueva sesión iniciada

password-changed-email-body =
    {-hello} @{$username},

    Tu contraseña ha sido cambiada.

    {-if-you-recognize-this-action}

    Si no, por favor contáctanos a la siguiente dirección de correo electrónico: {$support-email}

password-changed-email-subject = Contraseña cambiada

welcome-email-body =
    Hola @{$username},

    {-welcome-to-bofe}

    Si tienes alguna pregunta, por favor contáctanos en la siguiente dirección de correo electrónico: {$support-email}

welcome-email-subject = {-welcome-to-bofe}
