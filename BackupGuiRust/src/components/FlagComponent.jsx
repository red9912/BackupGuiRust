import React from 'react'
import { Flag, Segment } from 'semantic-ui-react'
import 'semantic-ui-css/semantic.min.css'

const FlagComponent = () => (
  <Segment>
    <Flag name='ae' />
    <Flag name='france' />
    <Flag name='myanmar' />
  </Segment>
)

export default FlagComponent